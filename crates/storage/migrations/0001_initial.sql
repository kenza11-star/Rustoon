CREATE TABLE providers (
    id      TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE contents (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    data        TEXT NOT NULL,
    updated_at  INTEGER NOT NULL,
    PRIMARY KEY (provider_id, content_id)
);
CREATE INDEX contents_updated ON contents (updated_at);

CREATE TABLE chapters (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    position    INTEGER NOT NULL,
    title       TEXT NOT NULL,
    language    TEXT,
    PRIMARY KEY (provider_id, content_id, chapter_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);
CREATE INDEX chapters_order ON chapters (provider_id, content_id, position);

CREATE TABLE library_entries (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    added_at    INTEGER NOT NULL,
    PRIMARY KEY (provider_id, content_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);

CREATE TABLE reading_progress (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    page_index  INTEGER NOT NULL,
    page_count  INTEGER NOT NULL,
    page_offset REAL NOT NULL,
    updated_at  INTEGER NOT NULL,
    PRIMARY KEY (provider_id, content_id, chapter_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);
CREATE INDEX reading_progress_updated ON reading_progress (updated_at);

CREATE TABLE bookmarks (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    page_index  INTEGER NOT NULL,
    created_at  INTEGER NOT NULL,
    PRIMARY KEY (provider_id, content_id, chapter_id, page_index),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
