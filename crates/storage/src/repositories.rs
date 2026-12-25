use rusqlite::{OptionalExtension, Row, params};
use rustoon_application::{
    BookmarkStore, ContentStore, LibraryStore, ProgressStore, SettingsStore, unix_ms_now,
};
use rustoon_domain::{
    Bookmark, Chapter, Content, ContentKey, CoreError, LibraryEntry, ReaderSettings,
    ReadingProgress, Result, SourceId,
};

use crate::Database;
use crate::database::storage_error;

const READER_SETTINGS_KEY: &str = "reader";

fn json_error(error: serde_json::Error) -> CoreError {
    CoreError::Storage(format!("stored record is unreadable: {error}"))
}

/// Turns a domain validation failure inside a row mapper into a SQLite error.
fn column<T>(value: Result<T>) -> rusqlite::Result<T> {
    value.map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
    })
}

fn progress_row(row: &Row<'_>) -> rusqlite::Result<ReadingProgress> {
    Ok(ReadingProgress {
        content: column(ContentKey::new(
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
        ))?,
        chapter_id: column(SourceId::new(row.get::<_, String>(2)?))?,
        page_index: row.get(3)?,
        page_count: row.get(4)?,
        page_offset: row.get(5)?,
        updated_at_unix_ms: row.get(6)?,
    })
}

const PROGRESS_COLUMNS: &str =
    "provider_id, content_id, chapter_id, page_index, page_count, page_offset, updated_at";

impl ContentStore for Database {
    fn upsert_content(&self, content: &Content) -> Result<()> {
        let data = serde_json::to_string(content).map_err(json_error)?;
        self.lock()
            .execute(
                "INSERT INTO contents (provider_id, content_id, data, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (provider_id, content_id)
                 DO UPDATE SET data = excluded.data, updated_at = excluded.updated_at",
                params![
                    content.key.provider_id.as_str(),
                    content.key.content_id.as_str(),
                    data,
                    unix_ms_now()
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn content(&self, key: &ContentKey) -> Result<Option<Content>> {
        let data: Option<String> = self
            .lock()
            .query_row(
                "SELECT data FROM contents WHERE provider_id = ?1 AND content_id = ?2",
                params![key.provider_id.as_str(), key.content_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        data.map(|d| serde_json::from_str(&d).map_err(json_error))
            .transpose()
    }

    fn replace_chapters(&self, key: &ContentKey, chapters: &[Chapter]) -> Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction().map_err(storage_error)?;
        // Chapters only count as new once the title's list has been seen before.
        let seen_before: bool = transaction
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM chapter_log
                 WHERE provider_id = ?1 AND content_id = ?2)",
                params![key.provider_id.as_str(), key.content_id.as_str()],
                |row| row.get(0),
            )
            .map_err(storage_error)?;
        transaction
            .execute(
                "DELETE FROM chapters WHERE provider_id = ?1 AND content_id = ?2",
                params![key.provider_id.as_str(), key.content_id.as_str()],
            )
            .map_err(storage_error)?;
        for chapter in chapters {
            if &chapter.content != key {
                return Err(CoreError::InvalidInput(
                    "chapter belongs to another title".into(),
                ));
            }
            transaction
                .execute(
                    "INSERT OR REPLACE INTO chapters
                     (provider_id, content_id, chapter_id, position, title, language)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        key.provider_id.as_str(),
                        key.content_id.as_str(),
                        chapter.id.as_str(),
                        chapter.order,
                        chapter.title,
                        chapter.language
                    ],
                )
                .map_err(storage_error)?;
            transaction
                .execute(
                    "INSERT OR IGNORE INTO chapter_log VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        key.provider_id.as_str(),
                        key.content_id.as_str(),
                        chapter.id.as_str(),
                        unix_ms_now(),
                        seen_before
                    ],
                )
                .map_err(storage_error)?;
        }
        transaction.commit().map_err(storage_error)
    }

    fn chapters(&self, key: &ContentKey) -> Result<Vec<Chapter>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT chapter_id, position, title, language FROM chapters
                 WHERE provider_id = ?1 AND content_id = ?2 ORDER BY position, chapter_id",
            )
            .map_err(storage_error)?;
        statement
            .query_map(
                params![key.provider_id.as_str(), key.content_id.as_str()],
                |row| {
                    Ok(Chapter {
                        content: key.clone(),
                        id: column(SourceId::new(row.get::<_, String>(0)?))?,
                        order: row.get(1)?,
                        title: row.get(2)?,
                        language: row.get(3)?,
                    })
                },
            )
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }
}

impl LibraryStore for Database {
    fn add_to_library(&self, key: &ContentKey, added_at_unix_ms: i64) -> Result<()> {
        self.lock()
            .execute(
                "INSERT OR IGNORE INTO library_entries (provider_id, content_id, added_at)
                 VALUES (?1, ?2, ?3)",
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    added_at_unix_ms
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn remove_from_library(&self, key: &ContentKey) -> Result<()> {
        self.lock()
            .execute(
                "DELETE FROM library_entries WHERE provider_id = ?1 AND content_id = ?2",
                params![key.provider_id.as_str(), key.content_id.as_str()],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn in_library(&self, key: &ContentKey) -> Result<bool> {
        self.lock()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM library_entries
                 WHERE provider_id = ?1 AND content_id = ?2)",
                params![key.provider_id.as_str(), key.content_id.as_str()],
                |row| row.get(0),
            )
            .map_err(storage_error)
    }

    fn library(&self) -> Result<Vec<LibraryEntry>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT c.data, l.added_at FROM library_entries l
                 JOIN contents c USING (provider_id, content_id)
                 ORDER BY l.added_at DESC, c.content_id",
            )
            .map_err(storage_error)?;
        let rows: Vec<(String, i64)> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(Iterator::collect)
            .map_err(storage_error)?;
        rows.into_iter()
            .map(|(data, added_at_unix_ms)| {
                Ok(LibraryEntry {
                    content: serde_json::from_str(&data).map_err(json_error)?,
                    added_at_unix_ms,
                })
            })
            .collect()
    }
}

impl ProgressStore for Database {
    fn save_progress(&self, p: &ReadingProgress) -> Result<()> {
        self.lock()
            .execute(
                "INSERT INTO reading_progress
                 (provider_id, content_id, chapter_id, page_index, page_count, page_offset, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (provider_id, content_id, chapter_id) DO UPDATE SET
                    page_index = excluded.page_index,
                    page_count = excluded.page_count,
                    page_offset = excluded.page_offset,
                    updated_at = excluded.updated_at
                 WHERE excluded.updated_at >= reading_progress.updated_at",
                params![
                    p.content.provider_id.as_str(),
                    p.content.content_id.as_str(),
                    p.chapter_id.as_str(),
                    p.page_index,
                    p.page_count,
                    p.page_offset,
                    p.updated_at_unix_ms
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn progress(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<ReadingProgress>> {
        self.lock()
            .query_row(
                &format!(
                    "SELECT {PROGRESS_COLUMNS} FROM reading_progress
                     WHERE provider_id = ?1 AND content_id = ?2 AND chapter_id = ?3"
                ),
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    chapter_id.as_str()
                ],
                progress_row,
            )
            .optional()
            .map_err(storage_error)
    }

    fn latest_progress(&self, key: &ContentKey) -> Result<Option<ReadingProgress>> {
        self.lock()
            .query_row(
                &format!(
                    "SELECT {PROGRESS_COLUMNS} FROM reading_progress
                     WHERE provider_id = ?1 AND content_id = ?2
                     ORDER BY updated_at DESC, rowid DESC LIMIT 1"
                ),
                params![key.provider_id.as_str(), key.content_id.as_str()],
                progress_row,
            )
            .optional()
            .map_err(storage_error)
    }

    fn recent_progress(&self, limit: u32) -> Result<Vec<ReadingProgress>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(&format!(
                "SELECT {PROGRESS_COLUMNS} FROM (
                    SELECT *, row_number() OVER (
                        PARTITION BY provider_id, content_id
                        ORDER BY updated_at DESC, rowid DESC
                    ) AS rank FROM reading_progress
                 ) WHERE rank = 1 ORDER BY updated_at DESC LIMIT ?1"
            ))
            .map_err(storage_error)?;
        statement
            .query_map(params![limit], progress_row)
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }

    fn clear_history(&self, key: &ContentKey) -> Result<()> {
        self.lock()
            .execute(
                "DELETE FROM reading_progress WHERE provider_id = ?1 AND content_id = ?2",
                params![key.provider_id.as_str(), key.content_id.as_str()],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn all_progress(&self) -> Result<Vec<ReadingProgress>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(&format!(
                "SELECT {PROGRESS_COLUMNS} FROM reading_progress
                 ORDER BY provider_id, content_id, chapter_id"
            ))
            .map_err(storage_error)?;
        statement
            .query_map([], progress_row)
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }
}

impl SettingsStore for Database {
    fn reader_settings(&self) -> Result<ReaderSettings> {
        let value: Option<String> = self
            .lock()
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![READER_SETTINGS_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        // Unreadable settings fall back to defaults instead of locking the reader.
        Ok(value
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default())
    }

    fn save_reader_settings(&self, settings: &ReaderSettings) -> Result<()> {
        let value = serde_json::to_string(settings).map_err(json_error)?;
        self.lock()
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                params![READER_SETTINGS_KEY, value],
            )
            .map_err(storage_error)?;
        Ok(())
    }
}

impl BookmarkStore for Database {
    fn add_bookmark(&self, b: &Bookmark) -> Result<()> {
        self.lock()
            .execute(
                "INSERT OR IGNORE INTO bookmarks
                 (provider_id, content_id, chapter_id, page_index, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    b.content.provider_id.as_str(),
                    b.content.content_id.as_str(),
                    b.chapter_id.as_str(),
                    b.page_index,
                    b.created_at_unix_ms
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn remove_bookmark(
        &self,
        key: &ContentKey,
        chapter_id: &SourceId,
        page_index: u32,
    ) -> Result<()> {
        self.lock()
            .execute(
                "DELETE FROM bookmarks WHERE provider_id = ?1 AND content_id = ?2
                 AND chapter_id = ?3 AND page_index = ?4",
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    chapter_id.as_str(),
                    page_index
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn bookmarks(&self, key: &ContentKey) -> Result<Vec<Bookmark>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT chapter_id, page_index, created_at FROM bookmarks
                 WHERE provider_id = ?1 AND content_id = ?2 ORDER BY chapter_id, page_index",
            )
            .map_err(storage_error)?;
        statement
            .query_map(
                params![key.provider_id.as_str(), key.content_id.as_str()],
                |row| {
                    Ok(Bookmark {
                        content: key.clone(),
                        chapter_id: column(SourceId::new(row.get::<_, String>(0)?))?,
                        page_index: row.get(1)?,
                        created_at_unix_ms: row.get(2)?,
                    })
                },
            )
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }

    fn all_bookmarks(&self) -> Result<Vec<Bookmark>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT provider_id, content_id, chapter_id, page_index, created_at
                 FROM bookmarks ORDER BY provider_id, content_id, chapter_id, page_index",
            )
            .map_err(storage_error)?;
        statement
            .query_map([], |row| {
                Ok(Bookmark {
                    content: column(ContentKey::new(
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                    ))?,
                    chapter_id: column(SourceId::new(row.get::<_, String>(2)?))?,
                    page_index: row.get(3)?,
                    created_at_unix_ms: row.get(4)?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }
}
