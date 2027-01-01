use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::domain::{
    CandidatePool, CompatibilityMode, MatchReport, Platform, ProfileSummary, TopMatchesResponse,
    UserFingerprint,
};
use crate::engine::{compute_match_fingerprints, fingerprint_from_profile};
use crate::providers::mock::seeded_profiles;
use crate::providers::{normalize_handle, ProviderError};
use crate::storage::SqliteStore;

/// Shared application state holding the living pool of UserFingerprints + SQLite persistence.
#[derive(Clone)]
pub struct ProfileStore {
    entries: Arc<RwLock<HashMap<String, UserFingerprint>>>,
    db: Option<SqliteStore>,
}

impl ProfileStore {
    pub fn new(db: Option<SqliteStore>) -> Self {
        let mut map = HashMap::new();

        // 1. Seed sample personas so Day-1 visitors can explore immediately
        for profile in seeded_profiles() {
            let key = profile.handle.to_lowercase();
            if db.as_ref().map(|d| d.is_opted_out(&key)).unwrap_or(false) {
                continue;
            }
            map.insert(key, fingerprint_from_profile(&profile));
        }

        // 2. Hydrate all real user fingerprints persisted in SQLite
        if let Some(ref sqlite) = db {
            match sqlite.load_all_fingerprints() {
                Ok(persisted) => {
                    let count = persisted.len();
                    for fp in persisted {
                        map.insert(fp.handle.to_lowercase(), fp);
                    }
                    tracing::info!("Hydrated {count} persisted user fingerprints from SQLite");
                }
                Err(e) => tracing::warn!("Failed to hydrate SQLite fingerprints: {e}"),
            }
        }

        Self {
            entries: Arc::new(RwLock::new(map)),
            db,
        }
    }

    pub async fn count(&self) -> (usize, usize) {
        let guard = self.entries.read().await;
        let total = guard.len();
        let real = guard
            .values()
            .filter(|fp| fp.platform == Platform::XArchive)
            .count();
        (total, real)
    }

    pub async fn list_summaries(&self) -> Vec<ProfileSummary> {
        let guard = self.entries.read().await;
        let mut list: Vec<ProfileSummary> = guard.values().map(ProfileSummary::from).collect();
        // Show real joined users first, then sample personas
        list.sort_by(|a, b| {
            let rank = |p: Platform| if p == Platform::XArchive { 0 } else { 1 };
            rank(a.platform)
                .cmp(&rank(b.platform))
                .then_with(|| a.handle.cmp(&b.handle))
        });
        list
    }

    pub async fn upsert_fingerprint(&self, mut fp: UserFingerprint) -> UserFingerprint {
        fp.handle = normalize_handle(&fp.handle);
        fp.features.handle = fp.handle.clone();
        fp.joined_at = chrono::Utc::now();

        if let Some(ref sqlite) = self.db {
            sqlite.clear_opt_out(&fp.handle);
            if let Err(e) = sqlite.save_fingerprint(&fp) {
                tracing::warn!("SQLite save failed for @{}: {e}", fp.handle);
            }
        }

        let mut guard = self.entries.write().await;
        guard.insert(fp.handle.clone(), fp.clone());
        fp
    }

    pub async fn remove_and_opt_out(&self, raw_handle: &str) -> Result<bool, ProviderError> {
        let key = normalize_handle(raw_handle);
        if key.is_empty() {
            return Err(ProviderError::Parse("Handle cannot be empty".into()));
        }
        let mut removed = false;
        {
            let mut guard = self.entries.write().await;
            if guard.remove(&key).is_some() {
                removed = true;
            }
        }
        if let Some(ref sqlite) = self.db {
            let db_removed = sqlite
                .opt_out_and_delete(&key)
                .map_err(ProviderError::Parse)?;
            removed = removed || db_removed;
        }
        Ok(removed)
    }

    pub async fn get(&self, raw_handle: &str) -> Result<UserFingerprint, ProviderError> {
        let key = normalize_handle(raw_handle);
        if key.is_empty() {
            return Err(ProviderError::NotFound("(empty)".into()));
        }
        let guard = self.entries.read().await;
        guard
            .get(&key)
            .cloned()
            .ok_or_else(|| ProviderError::NotFound(key))
    }

    pub async fn match_pair(
        &self,
        handle_a: &str,
        handle_b: &str,
        mode: CompatibilityMode,
    ) -> Result<MatchReport, ProviderError> {
        let a = self.get(handle_a).await?;
        let b = self.get(handle_b).await?;
        Ok(compute_match_fingerprints(&a, &b, mode))
    }

    /// Continuously scores the user against everyone in the live pool.
    /// `CandidatePool::MyCircle` filters to real X Archive members only (if any exist);
    /// `CandidatePool::CommunityIndex` scores against everyone in the pool.
    pub async fn find_top_matches(
        &self,
        handle: &str,
        mode: CompatibilityMode,
        pool: CandidatePool,
    ) -> Result<TopMatchesResponse, ProviderError> {
        let subject = self.get(handle).await?;
        let subject_key = subject.handle.to_lowercase();

        let guard = self.entries.read().await;
        let all_others: Vec<UserFingerprint> = guard
            .values()
            .filter(|e| e.handle.to_lowercase() != subject_key)
            .cloned()
            .collect();

        let candidates: Vec<UserFingerprint> = match pool {
            CandidatePool::MyCircle => {
                // "Real Members Only" filter
                let real_only: Vec<UserFingerprint> = all_others
                    .iter()
                    .filter(|e| e.platform == Platform::XArchive)
                    .cloned()
                    .collect();
                real_only
            }
            CandidatePool::CommunityIndex | CandidatePool::LiveSearch => all_others,
        };

        let candidates_evaluated = candidates.len();
        let mut reports: Vec<MatchReport> = candidates
            .iter()
            .map(|cand| compute_match_fingerprints(&subject, cand, mode))
            .collect();

        reports.sort_by(|a, b| b.overall_score.total_cmp(&a.overall_score));
        reports.truncate(3);

        Ok(TopMatchesResponse {
            mode,
            pool,
            subject: ProfileSummary::from(&subject),
            candidates_evaluated,
            top_matches: reports,
        })
    }
}
