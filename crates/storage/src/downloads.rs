use rusqlite::{OptionalExtension, Row, params};
use rustoon_application::{DownloadJob, DownloadStore};
use rustoon_domain::{ContentKey, Result, SourceId};

use crate::Database;
use crate::database::storage_error;

fn job(row: &Row<'_>) -> rusqlite::Result<DownloadJob> {
    let invalid = |e: rustoon_domain::CoreError| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    };
    Ok(DownloadJob {
        content: ContentKey::new(row.get::<_, String>(0)?, row.get::<_, String>(1)?)
            .map_err(invalid)?,
        chapter_id: SourceId::new(row.get::<_, String>(2)?).map_err(invalid)?,
        completed: row.get(3)?,
        total: row.get(4)?,
    })
}

const SELECT: &str =
    "SELECT provider_id, content_id, chapter_id, completed, total FROM download_jobs";

impl DownloadStore for Database {
    fn download_job(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<DownloadJob>> {
        self.lock()
            .query_row(
                &format!("{SELECT} WHERE provider_id = ?1 AND content_id = ?2 AND chapter_id = ?3"),
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    chapter_id.as_str()
                ],
                job,
            )
            .optional()
            .map_err(storage_error)
    }

    fn save_download_job(&self, j: &DownloadJob) -> Result<()> {
        self.lock()
            .execute(
                "INSERT OR REPLACE INTO download_jobs
                 (provider_id, content_id, chapter_id, completed, total)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    j.content.provider_id.as_str(),
                    j.content.content_id.as_str(),
                    j.chapter_id.as_str(),
                    j.completed,
                    j.total
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn remove_download_job(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<()> {
        self.lock()
            .execute(
                "DELETE FROM download_jobs
                 WHERE provider_id = ?1 AND content_id = ?2 AND chapter_id = ?3",
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    chapter_id.as_str()
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn download_jobs(&self) -> Result<Vec<DownloadJob>> {
        let connection = self.lock();
        let mut statement = connection.prepare(SELECT).map_err(storage_error)?;
        statement
            .query_map([], job)
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }
}
