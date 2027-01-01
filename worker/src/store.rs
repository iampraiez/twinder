//! D1-backed profile pool. Sample personas are built in memory and are read-only.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use worker::{D1Database, wasm_bindgen::JsValue};

use crate::ApiError;
use crate::domain::UserFingerprint;
use crate::engine::fingerprint_from_profile;
use crate::providers::{ProviderError, mock::seeded_profiles, normalize_handle};

const MAX_ROW_BYTES: usize = 1_500_000; // D1 caps a row at 2 MB

#[derive(Deserialize)]
struct Payload {
    payload_json: String,
}

fn seeds() -> &'static BTreeMap<String, UserFingerprint> {
    static SEEDS: OnceLock<BTreeMap<String, UserFingerprint>> = OnceLock::new();
    SEEDS.get_or_init(|| {
        seeded_profiles()
            .iter()
            .map(|p| (p.handle.to_lowercase(), fingerprint_from_profile(p)))
            .collect()
    })
}

fn s(v: &str) -> JsValue {
    JsValue::from_str(v)
}

fn now() -> JsValue {
    JsValue::from_f64(chrono::Utc::now().timestamp() as f64)
}

fn hash(key: &str) -> String {
    Sha256::digest(key.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub async fn all(db: &D1Database) -> Result<Vec<UserFingerprint>, ApiError> {
    let rows: Vec<Payload> = db
        .prepare("SELECT payload_json FROM fingerprints")
        .all()
        .await?
        .results()?;
    let mut pool = seeds().clone();
    for row in rows {
        if let Ok(fp) = serde_json::from_str::<UserFingerprint>(&row.payload_json) {
            pool.insert(fp.handle.clone(), fp);
        }
    }
    Ok(pool.into_values().collect())
}

pub async fn count(db: &D1Database) -> Result<(usize, usize), ApiError> {
    let real = db
        .prepare("SELECT COUNT(*) AS n FROM fingerprints")
        .first::<usize>(Some("n"))
        .await?
        .unwrap_or(0);
    Ok((seeds().len() + real, real))
}

pub async fn get(db: &D1Database, raw: &str) -> Result<UserFingerprint, ApiError> {
    let handle = normalize_handle(raw);
    if let Some(seed) = seeds().get(&handle) {
        return Ok(seed.clone());
    }
    let row = db
        .prepare("SELECT payload_json FROM fingerprints WHERE handle = ?1")
        .bind(&[s(&handle)])?
        .first::<Payload>(None)
        .await?;
    row.and_then(|r| serde_json::from_str(&r.payload_json).ok())
        .ok_or_else(|| ProviderError::NotFound(handle).into())
}

async fn stored_hash(db: &D1Database, handle: &str) -> Result<Option<String>, ApiError> {
    Ok(db
        .prepare("SELECT key_hash FROM edit_keys WHERE handle = ?1")
        .bind(&[s(handle)])?
        .first::<String>(Some("key_hash"))
        .await?)
}

/// First join claims the handle and returns its private key once; later writes need that key.
pub async fn upsert(
    db: &D1Database,
    mut fp: UserFingerprint,
    provided: Option<&str>,
) -> Result<(UserFingerprint, Option<String>), ApiError> {
    fp.handle = normalize_handle(&fp.handle);
    if fp.handle.is_empty() {
        return Err(ProviderError::Parse("Handle cannot be empty".into()).into());
    }
    if seeds().contains_key(&fp.handle) {
        return Err(ProviderError::Forbidden(fp.handle).into());
    }
    fp.features.handle = fp.handle.clone();
    fp.joined_at = chrono::Utc::now();
    let json = serde_json::to_string(&fp).map_err(worker::Error::from)?;
    if json.len() > MAX_ROW_BYTES || fp.handle.len() > 64 {
        return Err(ProviderError::Parse("Profile is too large.".into()).into());
    }

    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|e| worker::Error::RustError(e.to_string()))?;
    let fresh = format!("tw_{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>());

    // Atomic claim: two simultaneous first joins cannot both get a key.
    let claim = db
        .prepare("INSERT OR IGNORE INTO edit_keys (handle, key_hash, created_at) VALUES (?1, ?2, ?3)")
        .bind(&[s(&fp.handle), s(&hash(&fresh)), now()])?
        .run()
        .await?;
    let claimed = claim.meta()?.and_then(|m| m.changes).unwrap_or(0) > 0;
    let issued = if claimed {
        Some(fresh)
    } else {
        let expected = stored_hash(db, &fp.handle).await?;
        if provided.map(hash) != expected || expected.is_none() {
            return Err(ProviderError::Forbidden(fp.handle).into());
        }
        None
    };

    db.batch(vec![
        db.prepare("DELETE FROM opted_out WHERE handle = ?1").bind(&[s(&fp.handle)])?,
        db.prepare(
            "INSERT INTO fingerprints (handle, payload_json, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(handle) DO UPDATE SET
               payload_json = excluded.payload_json, updated_at = excluded.updated_at",
        )
        .bind(&[s(&fp.handle), s(&json), now()])?,
    ])
    .await?;
    Ok((fp, issued))
}

pub async fn remove(db: &D1Database, handle: &str, provided: Option<&str>) -> Result<bool, ApiError> {
    if seeds().contains_key(handle) {
        return Err(ProviderError::Forbidden(handle.into()).into());
    }
    let Some(expected) = stored_hash(db, handle).await? else {
        return Err(ProviderError::NotFound(handle.into()).into());
    };
    if provided.map(hash) != Some(expected) {
        return Err(ProviderError::Forbidden(handle.into()).into());
    }
    db.batch(vec![
        db.prepare("DELETE FROM fingerprints WHERE handle = ?1").bind(&[s(handle)])?,
        db.prepare("DELETE FROM edit_keys WHERE handle = ?1").bind(&[s(handle)])?,
        db.prepare("INSERT OR REPLACE INTO opted_out (handle, created_at) VALUES (?1, ?2)")
            .bind(&[s(handle), now()])?,
    ])
    .await?;
    Ok(true)
}
