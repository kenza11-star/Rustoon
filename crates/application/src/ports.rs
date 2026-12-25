use rustoon_domain::{
    Bookmark, Chapter, Content, ContentKey, LibraryEntry, PageRef, ProviderId, ReaderSettings,
    ReadingProgress, ReadingStatus, Result, SourceId,
};

pub trait ContentStore {
    fn upsert_content(&self, content: &Content) -> Result<()>;
    fn content(&self, key: &ContentKey) -> Result<Option<Content>>;
    /// Replaces the known chapter list of one title.
    fn replace_chapters(&self, key: &ContentKey, chapters: &[Chapter]) -> Result<()>;
    /// Chapters in reading order.
    fn chapters(&self, key: &ContentKey) -> Result<Vec<Chapter>>;
}

pub trait LibraryStore {
    /// Adding a title twice keeps the first timestamp.
    fn add_to_library(&self, key: &ContentKey, added_at_unix_ms: i64) -> Result<()>;
    fn remove_from_library(&self, key: &ContentKey) -> Result<()>;
    fn in_library(&self, key: &ContentKey) -> Result<bool>;
    /// Newest first.
    fn library(&self) -> Result<Vec<LibraryEntry>>;
}

pub trait ProgressStore {
    /// Keeps the newer of the stored and the given progress for the chapter.
    fn save_progress(&self, progress: &ReadingProgress) -> Result<()>;
    fn progress(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<ReadingProgress>>;
    fn latest_progress(&self, key: &ContentKey) -> Result<Option<ReadingProgress>>;
    /// The latest progress of each recently read title, newest first.
    fn recent_progress(&self, limit: u32) -> Result<Vec<ReadingProgress>>;
    fn clear_history(&self, key: &ContentKey) -> Result<()>;
    /// Every stored position, ordered by title and chapter.
    fn all_progress(&self) -> Result<Vec<ReadingProgress>>;
}

pub trait SettingsStore {
    fn reader_settings(&self) -> Result<ReaderSettings>;
    fn save_reader_settings(&self, settings: &ReaderSettings) -> Result<()>;
}

pub trait BookmarkStore {
    fn add_bookmark(&self, bookmark: &Bookmark) -> Result<()>;
    fn remove_bookmark(
        &self,
        key: &ContentKey,
        chapter_id: &SourceId,
        page_index: u32,
    ) -> Result<()>;
    fn bookmarks(&self, key: &ContentKey) -> Result<Vec<Bookmark>>;
    /// Every bookmark, ordered by title, chapter and page.
    fn all_bookmarks(&self) -> Result<Vec<Bookmark>>;
}

/// Page references kept so a chapter can be reopened without its provider.
pub trait PageListStore {
    fn page_list(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<Vec<PageRef>>>;
    fn save_page_list(
        &self,
        key: &ContentKey,
        chapter_id: &SourceId,
        pages: &[PageRef],
    ) -> Result<()>;
    /// Forgets the provider's page lists, except those of downloaded chapters.
    fn forget_page_lists(&self, provider: &ProviderId) -> Result<()>;
}

/// Which providers the user switched off. Unknown providers count as enabled.
pub trait ProviderStateStore {
    fn provider_enabled(&self, id: &ProviderId) -> Result<bool>;
    fn set_provider_enabled(&self, id: &ProviderId, enabled: bool) -> Result<()>;
    /// Notes the version now installed and returns the one noted before.
    fn record_provider_version(&self, id: &ProviderId, version: u32) -> Result<Option<u32>>;
}

/// A chapter saved for offline reading, complete or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadJob {
    pub content: ContentKey,
    pub chapter_id: SourceId,
    pub completed: u32,
    pub total: u32,
}

impl DownloadJob {
    pub fn is_complete(&self) -> bool {
        self.completed >= self.total
    }
}

pub trait DownloadStore {
    fn download_job(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<DownloadJob>>;
    fn save_download_job(&self, job: &DownloadJob) -> Result<()>;
    fn remove_download_job(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<()>;
    fn download_jobs(&self) -> Result<Vec<DownloadJob>>;
}

/// A chapter that appeared after its title was already known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewChapter {
    pub content: ContentKey,
    pub chapter_id: SourceId,
    pub found_at_unix_ms: i64,
}

/// What the user keeps about titles beyond reading positions.
pub trait ShelfStore {
    fn reading_status(&self, key: &ContentKey) -> Result<ReadingStatus>;
    /// Fails when the title is not in the library.
    fn set_reading_status(&self, key: &ContentKey, status: ReadingStatus) -> Result<()>;
    fn categories(&self) -> Result<Vec<String>>;
    fn create_category(&self, name: &str) -> Result<()>;
    fn delete_category(&self, name: &str) -> Result<()>;
    fn title_categories(&self, key: &ContentKey) -> Result<Vec<String>>;
    fn set_title_categories(&self, key: &ContentKey, names: &[String]) -> Result<()>;
    fn set_read(&self, key: &ContentKey, chapters: &[SourceId], read: bool) -> Result<()>;
    fn read_chapters(&self, key: &ContentKey) -> Result<Vec<SourceId>>;
    /// New chapters of library titles, newest first.
    fn new_chapters(&self, limit: u32) -> Result<Vec<NewChapter>>;
}
