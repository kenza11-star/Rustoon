CREATE TABLE cached_assets (
    key         TEXT PRIMARY KEY,
    bytes       INTEGER NOT NULL,
    last_access INTEGER NOT NULL
);
CREATE INDEX cached_assets_access ON cached_assets (last_access);
