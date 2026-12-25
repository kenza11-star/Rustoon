ALTER TABLE library_entries ADD COLUMN status TEXT NOT NULL DEFAULT 'Reading';

CREATE TABLE categories (
    name TEXT PRIMARY KEY
);

CREATE TABLE content_categories (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    category    TEXT NOT NULL REFERENCES categories (name) ON DELETE CASCADE,
    PRIMARY KEY (provider_id, content_id, category),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES library_entries (provider_id, content_id) ON DELETE CASCADE
);

CREATE TABLE chapter_reads (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    PRIMARY KEY (provider_id, content_id, chapter_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);

-- When each chapter was first listed. `is_new` marks chapters that appeared
-- after the title's list had already been seen once.
CREATE TABLE chapter_log (
    provider_id TEXT NOT NULL,
    content_id  TEXT NOT NULL,
    chapter_id  TEXT NOT NULL,
    found_at    INTEGER NOT NULL,
    is_new      INTEGER NOT NULL,
    PRIMARY KEY (provider_id, content_id, chapter_id),
    FOREIGN KEY (provider_id, content_id)
        REFERENCES contents (provider_id, content_id) ON DELETE CASCADE
);
CREATE INDEX chapter_log_new ON chapter_log (is_new, found_at);

INSERT INTO chapter_log
    SELECT provider_id, content_id, chapter_id, 0, 0 FROM chapters;

INSERT INTO chapter_reads
    SELECT provider_id, content_id, chapter_id FROM reading_progress
    WHERE page_index + 1 >= page_count;

-- Reaching the last page marks a chapter as read.
CREATE TRIGGER read_on_insert AFTER INSERT ON reading_progress
WHEN NEW.page_index + 1 >= NEW.page_count
BEGIN
    INSERT OR IGNORE INTO chapter_reads
    VALUES (NEW.provider_id, NEW.content_id, NEW.chapter_id);
END;

CREATE TRIGGER read_on_update AFTER UPDATE ON reading_progress
WHEN NEW.page_index + 1 >= NEW.page_count
BEGIN
    INSERT OR IGNORE INTO chapter_reads
    VALUES (NEW.provider_id, NEW.content_id, NEW.chapter_id);
END;
