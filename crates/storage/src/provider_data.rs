use rusqlite::{OptionalExtension, params};
use rustoon_application::{PageListStore, ProviderStateStore};
use rustoon_domain::{ContentKey, CoreError, PageRef, ProviderId, Result, SourceId};

use crate::Database;
use crate::database::storage_error;

impl PageListStore for Database {
    fn page_list(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<Vec<PageRef>>> {
        let data: Option<String> = self
            .lock()
            .query_row(
                "SELECT data FROM page_lists
                 WHERE provider_id = ?1 AND content_id = ?2 AND chapter_id = ?3",
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    chapter_id.as_str()
                ],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        // An unreadable list is treated as absent and fetched again.
        Ok(data.and_then(|d| serde_json::from_str(&d).ok()))
    }

    fn save_page_list(
        &self,
        key: &ContentKey,
        chapter_id: &SourceId,
        pages: &[PageRef],
    ) -> Result<()> {
        let data = serde_json::to_string(pages)
            .map_err(|e| CoreError::Storage(format!("cannot store pages: {e}")))?;
        self.lock()
            .execute(
                "INSERT OR REPLACE INTO page_lists (provider_id, content_id, chapter_id, data)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    key.provider_id.as_str(),
                    key.content_id.as_str(),
                    chapter_id.as_str(),
                    data
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn forget_page_lists(&self, provider: &ProviderId) -> Result<()> {
        self.lock()
            .execute(
                "DELETE FROM page_lists WHERE provider_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM download_jobs d
                     WHERE d.provider_id = page_lists.provider_id
                       AND d.content_id = page_lists.content_id
                       AND d.chapter_id = page_lists.chapter_id)",
                params![provider.as_str()],
            )
            .map_err(storage_error)?;
        Ok(())
    }
}

impl ProviderStateStore for Database {
    fn provider_enabled(&self, id: &ProviderId) -> Result<bool> {
        let enabled: Option<bool> = self
            .lock()
            .query_row(
                "SELECT enabled FROM providers WHERE id = ?1",
                params![id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        Ok(enabled.unwrap_or(true))
    }

    fn set_provider_enabled(&self, id: &ProviderId, enabled: bool) -> Result<()> {
        self.lock()
            .execute(
                "INSERT INTO providers (id, enabled) VALUES (?1, ?2)
                 ON CONFLICT (id) DO UPDATE SET enabled = excluded.enabled",
                params![id.as_str(), enabled],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn record_provider_version(&self, id: &ProviderId, version: u32) -> Result<Option<u32>> {
        let mut connection = self.lock();
        let transaction = connection.transaction().map_err(storage_error)?;
        let previous: Option<u32> = transaction
            .query_row(
                "SELECT version FROM providers WHERE id = ?1",
                params![id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?
            .flatten();
        transaction
            .execute(
                "INSERT INTO providers (id, version) VALUES (?1, ?2)
                 ON CONFLICT (id) DO UPDATE SET version = excluded.version",
                params![id.as_str(), version],
            )
            .map_err(storage_error)?;
        transaction.commit().map_err(storage_error)?;
        Ok(previous)
    }
}
