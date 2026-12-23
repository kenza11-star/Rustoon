CREATE TABLE page_lists (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    data        TEXT NOT NULL,
    PRIMARY KEY (provider_id, content_id, chapter_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);
