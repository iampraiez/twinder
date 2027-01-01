use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::domain::UserFingerprint;

/// Thread-safe SQLite persistence layer for twinder.
/// Stores ONLY compact mathematical fingerprints (~4 KB each) + per-handle private edit keys.
#[derive(Clone)]
pub struct SqliteStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        Self::init_schema(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        Self::init_schema(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    fn init_schema(conn: &Connection) -> Result<(), String> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS fingerprints (
                 handle TEXT PRIMARY KEY,
                 payload_json TEXT NOT NULL,
                 updated_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS edit_keys (
                 handle TEXT PRIMARY KEY,
                 edit_key TEXT NOT NULL,
                 created_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS opted_out (
                 handle TEXT PRIMARY KEY,
                 created_at INTEGER NOT NULL
             );",
        )
        .map_err(|e| e.to_string())
    }

    pub fn save_fingerprint(&self, fp: &UserFingerprint) -> Result<(), String> {
        let key = fp.handle.to_lowercase();
        let json = serde_json::to_string(fp).map_err(|e| e.to_string())?;
        let now = Utc::now().timestamp();

        let guard = self.conn.lock().map_err(|e| e.to_string())?;
        guard
            .execute(
                "INSERT INTO fingerprints (handle, payload_json, updated_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(handle) DO UPDATE SET
                   payload_json = excluded.payload_json,
                   updated_at = excluded.updated_at",
                params![key, json, now],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn load_all_fingerprints(&self) -> Result<Vec<UserFingerprint>, String> {
        let guard = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = guard
            .prepare(
                "SELECT payload_json FROM fingerprints
                 WHERE handle NOT IN (SELECT handle FROM opted_out)",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;

        let mut out = Vec::new();
        for json in rows.flatten() {
            if let Ok(fp) = serde_json::from_str::<UserFingerprint>(&json) {
                out.push(fp);
            }
        }
        Ok(out)
    }

    pub fn save_edit_key(&self, handle: &str, edit_key: &str) -> Result<(), String> {
        let key = handle.trim().trim_start_matches('@').to_lowercase();
        let now = Utc::now().timestamp();
        let guard = self.conn.lock().map_err(|e| e.to_string())?;
        guard
            .execute(
                "INSERT OR REPLACE INTO edit_keys (handle, edit_key, created_at) VALUES (?1, ?2, ?3)",
                params![key, edit_key, now],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_edit_key(&self, handle: &str) -> Option<String> {
        let key = handle.trim().trim_start_matches('@').to_lowercase();
        let Ok(guard) = self.conn.lock() else {
            return None;
        };
        guard
            .query_row(
                "SELECT edit_key FROM edit_keys WHERE handle = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .ok()
    }

    pub fn opt_out_and_delete(&self, handle: &str) -> Result<bool, String> {
        let key = handle.trim().trim_start_matches('@').to_lowercase();
        let now = Utc::now().timestamp();
        let guard = self.conn.lock().map_err(|e| e.to_string())?;
        let deleted = guard
            .execute("DELETE FROM fingerprints WHERE handle = ?1", params![key])
            .map_err(|e| e.to_string())?;
        let _ = guard.execute("DELETE FROM edit_keys WHERE handle = ?1", params![key]);
        guard
            .execute(
                "INSERT OR REPLACE INTO opted_out (handle, created_at) VALUES (?1, ?2)",
                params![key, now],
            )
            .map_err(|e| e.to_string())?;
        Ok(deleted > 0)
    }

    pub fn is_opted_out(&self, handle: &str) -> bool {
        let key = handle.trim().trim_start_matches('@').to_lowercase();
        let Ok(guard) = self.conn.lock() else {
            return false;
        };
        guard
            .query_row(
                "SELECT 1 FROM opted_out WHERE handle = ?1",
                params![key],
                |_| Ok(true),
            )
            .unwrap_or(false)
    }

    pub fn clear_opt_out(&self, handle: &str) {
        let key = handle.trim().trim_start_matches('@').to_lowercase();
        if let Ok(guard) = self.conn.lock() {
            let _ = guard.execute("DELETE FROM opted_out WHERE handle = ?1", params![key]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fingerprint_from_profile;
    use crate::providers::mock::seeded_profiles;

    #[test]
    fn saves_loads_and_opts_out_fingerprints() {
        let db = SqliteStore::open_in_memory().unwrap();
        let sample = fingerprint_from_profile(&seeded_profiles().into_iter().next().unwrap());
        db.save_fingerprint(&sample).unwrap();
        db.save_edit_key(&sample.handle, "tw_testkey123").unwrap();
        assert_eq!(db.get_edit_key(&sample.handle).as_deref(), Some("tw_testkey123"));

        let loaded = db.load_all_fingerprints().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].handle, sample.handle);

        assert!(db.opt_out_and_delete(&sample.handle).unwrap());
        assert!(db.is_opted_out(&sample.handle));
        assert!(db.get_edit_key(&sample.handle).is_none());
        assert!(db.load_all_fingerprints().unwrap().is_empty());
    }

    #[test]
    fn persisted_fingerprint_never_contains_source_post_text() {
        let db = SqliteStore::open_in_memory().unwrap();
        let mut profile = seeded_profiles().into_iter().next().unwrap();
        let private_text = "unique archive phrase must remain only on this device";
        profile.posts[0].text = private_text.into();
        let fingerprint = fingerprint_from_profile(&profile);

        db.save_fingerprint(&fingerprint).unwrap();
        let guard = db.conn.lock().unwrap();
        let stored: String = guard
            .query_row(
                "SELECT payload_json FROM fingerprints WHERE handle = ?1",
                params![fingerprint.handle.to_lowercase()],
                |row| row.get(0),
            )
            .unwrap();

        assert!(!stored.contains(private_text));
        assert!(!stored.contains("\"text\""));
    }
}
