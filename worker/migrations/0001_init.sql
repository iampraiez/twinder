CREATE TABLE IF NOT EXISTS fingerprints (
    handle TEXT PRIMARY KEY,
    payload_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS edit_keys (
    handle TEXT PRIMARY KEY,
    key_hash TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS opted_out (
    handle TEXT PRIMARY KEY,
    created_at INTEGER NOT NULL
);
