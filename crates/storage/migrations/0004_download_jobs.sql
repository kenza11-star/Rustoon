CREATE TABLE download_jobs (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    completed   INTEGER NOT NULL,
    total       INTEGER NOT NULL,
    PRIMARY KEY (provider_id, content_id, chapter_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);
