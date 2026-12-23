use rusqlite::{OptionalExtension, Row, params};
use rustoon_cache::{CacheEntry, CacheIndex};
use rustoon_domain::Result;

use crate::Database;
use crate::database::storage_error;

fn entry(row: &Row<'_>) -> rusqlite::Result<CacheEntry> {
    Ok(CacheEntry {
        key: row.get(0)?,
        bytes: row.get::<_, i64>(1)?.max(0) as u64,
        last_access_unix_ms: row.get(2)?,
    })
}

impl CacheIndex for Database {
    fn cache_entry(&self, key: &str) -> Result<Option<CacheEntry>> {
        self.lock()
            .query_row(
                "SELECT key, bytes, last_access FROM cached_assets WHERE key = ?1",
                params![key],
                entry,
            )
            .optional()
            .map_err(storage_error)
    }

    fn put_cache_entry(&self, e: &CacheEntry) -> Result<()> {
        self.lock()
            .execute(
                "INSERT OR REPLACE INTO cached_assets (key, bytes, last_access)
                 VALUES (?1, ?2, ?3)",
                params![
                    e.key,
                    i64::try_from(e.bytes).unwrap_or(i64::MAX),
                    e.last_access_unix_ms
                ],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    fn remove_cache_entry(&self, key: &str) -> Result<()> {
        self.lock()
            .execute("DELETE FROM cached_assets WHERE key = ?1", params![key])
            .map_err(storage_error)?;
        Ok(())
    }

    fn cache_entries(&self) -> Result<Vec<CacheEntry>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare("SELECT key, bytes, last_access FROM cached_assets")
            .map_err(storage_error)?;
        statement
            .query_map([], entry)
            .and_then(Iterator::collect)
            .map_err(storage_error)
    }
}
