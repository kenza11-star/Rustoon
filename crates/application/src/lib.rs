//! Use cases, plus the ports that storage adapters implement.

mod library_service;
mod ports;
mod reader_service;
mod settings_service;

pub use library_service::LibraryService;
pub use ports::{
    BookmarkStore, ContentStore, DownloadJob, DownloadStore, LibraryStore, PageListStore,
    ProgressStore, ProviderStateStore, SettingsStore,
};
pub use reader_service::ReaderService;
pub use settings_service::SettingsService;

/// Milliseconds since the Unix epoch.
pub fn unix_ms_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}
