use std::collections::HashMap;
use std::io::Read;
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

/// Shared application state holding the living pool of UserFingerprints, private edit keys, and SQLite.
#[derive(Clone)]
pub struct ProfileStore {
    entries: Arc<RwLock<HashMap<String, UserFingerprint>>>,
    /// In-memory mirror of private edit keys (also persisted in SQLite `edit_keys`).
    edit_keys: Arc<RwLock<HashMap<String, String>>>,
    db: Option<SqliteStore>,
}

impl ProfileStore {
    pub fn new(db: Option<SqliteStore>) -> Self {
        let mut map = HashMap::new();
        let mut keys = HashMap::new();

        // 1. Seed sample personas (locked with internal keys so they cannot be hijacked/deleted publicly)
        for profile in seeded_profiles() {
            let key = profile.handle.to_lowercase();
            if db.as_ref().map(|d| d.is_opted_out(&key)).unwrap_or(false) {
                continue;
            }
            map.insert(key.clone(), fingerprint_from_profile(&profile));
            keys.insert(key, generate_edit_key());
        }

        // 2. Hydrate all real user fingerprints + their edit keys from SQLite
        if let Some(ref sqlite) = db {
            match sqlite.load_all_fingerprints() {
                Ok(persisted) => {
                    let count = persisted.len();
                    for fp in persisted {
                        let k = fp.handle.to_lowercase();
                        if let Some(ek) = sqlite.get_edit_key(&k) {
                            keys.insert(k.clone(), ek);
                        } else {
                            // Backfill an edit key for legacy rows created before edit-key auth
                            let ek = generate_edit_key();
                            let _ = sqlite.save_edit_key(&k, &ek);
                            keys.insert(k.clone(), ek);
                        }
                        map.insert(k, fp);
                    }
                    tracing::info!("Hydrated {count} persisted user fingerprints from SQLite");
                }
                Err(e) => tracing::warn!("Failed to hydrate SQLite fingerprints: {e}"),
            }
        }

        Self {
            entries: Arc::new(RwLock::new(map)),
            edit_keys: Arc::new(RwLock::new(keys)),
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
        list.sort_by(|a, b| {
            let rank = |p: Platform| if p == Platform::XArchive { 0 } else { 1 };
            rank(a.platform)
                .cmp(&rank(b.platform))
                .then_with(|| a.handle.cmp(&b.handle))
        });
        list
    }

    /// Create or update a user's fingerprint.
    /// - If `@handle` is new: issues a fresh private `edit_key` and returns `Some(edit_key)` once.
    /// - If `@handle` already exists: requires `provided_key` to match the stored key, else `Forbidden`.
    pub async fn upsert_fingerprint(
        &self,
        mut fp: UserFingerprint,
        provided_key: Option<&str>,
    ) -> Result<(UserFingerprint, Option<String>), ProviderError> {
        fp.handle = normalize_handle(&fp.handle);
        if fp.handle.is_empty() {
            return Err(ProviderError::Parse("Handle cannot be empty".into()));
        }
        fp.features.handle = fp.handle.clone();
        fp.joined_at = chrono::Utc::now();

        let existing_key = {
            let keys_guard = self.edit_keys.read().await;
            keys_guard.get(&fp.handle).cloned()
        };

        let issued_key = if let Some(expected) = existing_key {
            let valid = provided_key
                .map(|k| constant_time_eq(k.trim().as_bytes(), expected.as_bytes()))
                .unwrap_or(false);
            if !valid {
                return Err(ProviderError::Forbidden(fp.handle));
            }
            None
        } else {
            let fresh = generate_edit_key();
            if let Some(ref sqlite) = self.db {
                sqlite.clear_opt_out(&fp.handle);
                let _ = sqlite.save_edit_key(&fp.handle, &fresh);
            }
            let mut keys_guard = self.edit_keys.write().await;
            keys_guard.insert(fp.handle.clone(), fresh.clone());
            Some(fresh)
        };

        if let Some(ref sqlite) = self.db {
            if let Err(e) = sqlite.save_fingerprint(&fp) {
                tracing::warn!("SQLite save failed for @{}: {e}", fp.handle);
            }
        }

        let mut guard = self.entries.write().await;
        guard.insert(fp.handle.clone(), fp.clone());
        Ok((fp, issued_key))
    }

    /// Permanently remove a handle from the pool — requires its private edit key.
    pub async fn remove_and_opt_out(
        &self,
        raw_handle: &str,
        provided_key: Option<&str>,
    ) -> Result<bool, ProviderError> {
        let key = normalize_handle(raw_handle);
        if key.is_empty() {
            return Err(ProviderError::Parse("Handle cannot be empty".into()));
        }

        let expected = {
            let keys_guard = self.edit_keys.read().await;
            keys_guard.get(&key).cloned()
        };
        let Some(expected_key) = expected else {
            return Err(ProviderError::NotFound(key));
        };

        let valid = provided_key
            .map(|k| constant_time_eq(k.trim().as_bytes(), expected_key.as_bytes()))
            .unwrap_or(false);
        if !valid {
            return Err(ProviderError::Forbidden(key));
        }

        let mut removed = false;
        {
            let mut guard = self.entries.write().await;
            if guard.remove(&key).is_some() {
                removed = true;
            }
        }
        {
            let mut keys_guard = self.edit_keys.write().await;
            keys_guard.remove(&key);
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
            CandidatePool::MyCircle => all_others
                .iter()
                .filter(|e| e.platform == Platform::XArchive)
                .cloned()
                .collect(),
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

/// Cryptographically random 256-bit private edit key read from `/dev/urandom`.
fn generate_edit_key() -> String {
    let mut bytes = [0u8; 32];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let _ = f.read_exact(&mut bytes);
    } else {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = ((nanos >> ((i % 16) * 8)) ^ (i as u128 * 0x9e37_79b9)) as u8;
        }
    }
    let mut out = String::with_capacity(67);
    out.push_str("tw_");
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::SocialProfile;

    fn sample_fp(handle: &str) -> UserFingerprint {
        let prof = SocialProfile {
            handle: handle.into(),
            display_name: handle.into(),
            bio: "rust builder".into(),
            avatar_url: None,
            platform: Platform::XArchive,
            followers_count: 10,
            following_count: 0,
            posts: Vec::new(),
            following: Vec::new(),
            tags: Vec::new(),
        };
        fingerprint_from_profile(&prof)
    }

    #[tokio::test]
    async fn edit_key_blocks_unauthorized_overwrite_and_delete() {
        let store = ProfileStore::new(None);
        let fp = sample_fp("alice_secure");

        // 1. First join succeeds and issues a private edit key
        let (_, issued) = store.upsert_fingerprint(fp.clone(), None).await.unwrap();
        let edit_key = issued.expect("expected edit key on first join");
        assert!(edit_key.starts_with("tw_"));

        // 2. Overwriting without key or with wrong key is rejected
        assert!(matches!(
            store.upsert_fingerprint(fp.clone(), None).await,
            Err(ProviderError::Forbidden(_))
        ));
        assert!(matches!(
            store.upsert_fingerprint(fp.clone(), Some("tw_wrong")).await,
            Err(ProviderError::Forbidden(_))
        ));

        // 3. Updating with the valid key succeeds
        let (_, second_key) = store
            .upsert_fingerprint(fp.clone(), Some(&edit_key))
            .await
            .unwrap();
        assert!(second_key.is_none());

        // 4. Deleting without key is rejected; deleting with valid key succeeds
        assert!(matches!(
            store.remove_and_opt_out("alice_secure", None).await,
            Err(ProviderError::Forbidden(_))
        ));
        assert!(store
            .remove_and_opt_out("alice_secure", Some(&edit_key))
            .await
            .unwrap());
    }
}
