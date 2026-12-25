//! Use cases, plus the ports that storage adapters implement.

mod backup;
mod library_service;
mod ports;
mod reader_service;
mod settings_service;

pub use backup::{BackupService, MAX_BACKUP_BYTES, RestoreSummary};
pub use library_service::LibraryService;
pub use ports::{
    BookmarkStore, ContentStore, DownloadJob, DownloadStore, LibraryStore, NewChapter,
    PageListStore, ProgressStore, ProviderStateStore, SettingsStore, ShelfStore,
};
pub use reader_service::ReaderService;
pub use settings_service::SettingsService;

// The standard clock panics in a browser.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
use web_time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the Unix epoch.
pub fn unix_ms_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}
