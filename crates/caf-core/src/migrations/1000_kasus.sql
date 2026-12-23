CREATE TABLE kasus (
    id TEXT PRIMARY KEY,
    nama TEXT NOT NULL,
    isi TEXT NOT NULL,
    rev INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT,
    origin_device_id TEXT NOT NULL,
    owner_profile_id TEXT NOT NULL,
    visibility TEXT NOT NULL DEFAULT 'private'
);
CREATE INDEX idx_kasus_pemilik ON kasus (owner_profile_id, deleted_at);
