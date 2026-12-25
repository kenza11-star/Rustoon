use rusqlite::{OptionalExtension, params};
use rustoon_application::{NewChapter, ShelfStore};
use rustoon_domain::{ContentKey, CoreError, ReadingStatus, Result, SourceId};

use crate::Database;
use crate::database::storage_error;

fn key_params(key: &ContentKey) -> [&str; 2] {
    [key.provider_id.as_str(), key.content_id.as_str()]
}

fn source_id(value: String) -> Result<SourceId> {
    SourceId::new(value)
}

impl ShelfStore for Database {
    fn reading_status(&self, key: &ContentKey) -> Result<ReadingStatus> {
        let value: Option<String> = self
            .lock()
            .query_row(
                "SELECT status FROM library_entries WHERE provider_id = ?1 AND content_id = ?2",
                key_params(key),
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        Ok(value
            .and_then(|v| serde_json::from_value(v.into()).ok())
            .unwrap_or_default())
    }

    fn set_reading_status(&self, key: &ContentKey, status: ReadingStatus) -> Result<()> {
        let value = serde_json::to_value(status)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .ok_or_else(|| CoreError::Storage("unknown reading status".into()))?;
        let [provider, content] = key_params(key);
        let changed = self
            .lock()
            .execute(
                "UPDATE library_entries SET status = ?3
                 WHERE provider_id = ?1 AND content_id = ?2",
                params![provider, content, value],
            )
            .map_err(storage_error)?;
        if changed == 0 {
            return Err(CoreError::NotFound);
        }
        Ok(())
    }

    fn categories(&self) -> Result<Vec<String>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare("SELECT name FROM categories ORDER BY name COLLATE NOCASE")
            .map_err(storage_error)?;
        statement
            .query_map([], |row| row.get(0))
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }

    fn create_category(&self, name: &str) -> Result<()> {
        self.lock()
            .execute("INSERT OR IGNORE INTO categories VALUES (?1)", [name])
            .map_err(storage_error)?;
        Ok(())
    }

    fn delete_category(&self, name: &str) -> Result<()> {
        self.lock()
            .execute("DELETE FROM categories WHERE name = ?1", [name])
            .map_err(storage_error)?;
        Ok(())
    }

    fn title_categories(&self, key: &ContentKey) -> Result<Vec<String>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT category FROM content_categories
                 WHERE provider_id = ?1 AND content_id = ?2 ORDER BY category COLLATE NOCASE",
            )
            .map_err(storage_error)?;
        statement
            .query_map(key_params(key), |row| row.get(0))
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }

    fn set_title_categories(&self, key: &ContentKey, names: &[String]) -> Result<()> {
        let [provider, content] = key_params(key);
        let mut connection = self.lock();
        let transaction = connection.transaction().map_err(storage_error)?;
        transaction
            .execute(
                "DELETE FROM content_categories WHERE provider_id = ?1 AND content_id = ?2",
                [provider, content],
            )
            .map_err(storage_error)?;
        for name in names {
            transaction
                .execute("INSERT OR IGNORE INTO categories VALUES (?1)", [name])
                .map_err(storage_error)?;
            transaction
                .execute(
                    "INSERT OR IGNORE INTO content_categories VALUES (?1, ?2, ?3)",
                    params![provider, content, name],
                )
                .map_err(storage_error)?;
        }
        transaction.commit().map_err(storage_error)
    }

    fn set_read(&self, key: &ContentKey, chapters: &[SourceId], read: bool) -> Result<()> {
        let [provider, content] = key_params(key);
        let sql = if read {
            "INSERT OR IGNORE INTO chapter_reads VALUES (?1, ?2, ?3)"
        } else {
            "DELETE FROM chapter_reads
             WHERE provider_id = ?1 AND content_id = ?2 AND chapter_id = ?3"
        };
        let mut connection = self.lock();
        let transaction = connection.transaction().map_err(storage_error)?;
        for chapter in chapters {
            transaction
                .execute(sql, params![provider, content, chapter.as_str()])
                .map_err(storage_error)?;
        }
        transaction.commit().map_err(storage_error)
    }

    fn read_chapters(&self, key: &ContentKey) -> Result<Vec<SourceId>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT chapter_id FROM chapter_reads
                 WHERE provider_id = ?1 AND content_id = ?2 ORDER BY chapter_id",
            )
            .map_err(storage_error)?;
        let ids: Vec<String> = statement
            .query_map(key_params(key), |row| row.get(0))
            .and_then(Iterator::collect)
            .map_err(storage_error)?;
        ids.into_iter().map(source_id).collect()
    }

    fn new_chapters(&self, limit: u32) -> Result<Vec<NewChapter>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT g.provider_id, g.content_id, g.chapter_id, g.found_at
                 FROM chapter_log g
                 JOIN library_entries l USING (provider_id, content_id)
                 JOIN chapters c USING (provider_id, content_id, chapter_id)
                 WHERE g.is_new = 1
                 ORDER BY g.found_at DESC, c.position DESC LIMIT ?1",
            )
            .map_err(storage_error)?;
        let rows: Vec<(String, String, String, i64)> = statement
            .query_map([limit], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .and_then(Iterator::collect)
            .map_err(storage_error)?;
        rows.into_iter()
            .map(|(provider, content, chapter, found_at_unix_ms)| {
                Ok(NewChapter {
                    content: ContentKey::new(provider, content)?,
                    chapter_id: source_id(chapter)?,
                    found_at_unix_ms,
                })
            })
            .collect()
    }
}
