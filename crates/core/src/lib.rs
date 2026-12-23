//! Composition root: wires storage, providers and use cases together.
//! The mobile facade and the desktop app both build on this type.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustoon_application::{ContentStore, LibraryService, ReaderService, SettingsService};
use rustoon_cache::{FileCache, cache_key};
use rustoon_storage::Database;

pub use rustoon_reader::{Side, Step, adjacent_chapter, prefetch_window, step};

pub use rustoon_domain::{
    Background, Bookmark, Chapter, Content, ContentKey, CoreError, FitMode, LibraryEntry, License,
    PageRef, PageSource, ReaderSettings, ReadingDirection, ReadingMode, ReadingProgress, Result,
    SourceId,
};

/// Upper bound for cached page images.
const CACHE_QUOTA_BYTES: u64 = 256 * 1024 * 1024;

pub struct Rustoon {
    db: Arc<Database>,
    cache: FileCache<Database>,
    pub library: LibraryService<Database>,
    pub reader: ReaderService<Database>,
    pub settings: SettingsService<Database>,
}

impl Rustoon {
    /// Opens (or creates) the database inside `data_dir`. Page images go to
    /// `cache_dir`. Both folders must be private to the app.
    pub fn open(data_dir: &Path, cache_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(data_dir)
            .map_err(|e| CoreError::Storage(format!("cannot create the data folder: {e}")))?;
        let db = Arc::new(Database::open(&data_dir.join("rustoon.db"))?);
        let app = Self {
            cache: FileCache::open(&cache_dir.join("pages"), CACHE_QUOTA_BYTES, db.clone())?,
            library: LibraryService::new(db.clone()),
            reader: ReaderService::new(db.clone()),
            settings: SettingsService::new(db.clone()),
            db,
        };
        app.seed_demo_catalog()?;
        Ok(app)
    }

    fn seed_demo_catalog(&self) -> Result<()> {
        for content in rustoon_provider_demo::catalog() {
            self.db.upsert_content(&content)?;
            self.db
                .replace_chapters(&content.key, &rustoon_provider_demo::chapters(&content.key))?;
        }
        Ok(())
    }

    pub fn catalog(&self) -> Result<Vec<Content>> {
        Ok(rustoon_provider_demo::catalog())
    }

    pub fn content(&self, key: &ContentKey) -> Result<Content> {
        self.db.content(key)?.ok_or(CoreError::NotFound)
    }

    pub fn chapters(&self, key: &ContentKey) -> Result<Vec<Chapter>> {
        self.db.chapters(key)
    }

    /// Ordered page references of one chapter. No image is loaded.
    pub fn pages(&self, key: &ContentKey, chapter: &SourceId) -> Result<Vec<PageRef>> {
        rustoon_reader::ordered_pages(rustoon_provider_demo::pages(key, chapter)?)
    }

    /// The image of one page as a file, produced on first use.
    pub fn page_file(&self, key: &ContentKey, chapter: &SourceId, index: u32) -> Result<PathBuf> {
        let pages = self.pages(key, chapter)?;
        let page = pages.get(index as usize).ok_or(CoreError::NotFound)?;
        self.asset_file(&page.source)
    }

    pub fn cover_file(&self, key: &ContentKey) -> Result<Option<PathBuf>> {
        let cover = self.content(key)?.cover;
        cover.map(|source| self.asset_file(&source)).transpose()
    }

    /// Drops a cached page that could not be decoded, so it is produced again.
    pub fn discard_page_file(
        &self,
        key: &ContentKey,
        chapter: &SourceId,
        index: u32,
    ) -> Result<()> {
        let pages = self.pages(key, chapter)?;
        let page = pages.get(index as usize).ok_or(CoreError::NotFound)?;
        self.cache.remove(&asset_key(&page.source))
    }

    pub fn cache_size_bytes(&self) -> Result<u64> {
        self.cache.size_bytes()
    }

    pub fn clear_cache(&self) -> Result<()> {
        self.cache.clear()
    }

    fn asset_file(&self, source: &PageSource) -> Result<PathBuf> {
        let key = asset_key(source);
        if let Some(path) = self.cache.get(&key)? {
            return Ok(path);
        }
        match source {
            PageSource::Generated { seed } => self
                .cache
                .put_bytes(&key, &rustoon_provider_demo::render(seed)?),
            PageSource::Https { .. } => Err(CoreError::NotPermitted(
                "no network provider is installed".into(),
            )),
        }
    }
}

fn asset_key(source: &PageSource) -> String {
    match source {
        PageSource::Generated { seed } => cache_key(&["generated", seed]),
        PageSource::Https { url } => cache_key(&["https", url]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_and_progress_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let key = {
            let app = Rustoon::open(dir.path(), dir.path()).unwrap();
            let key = app.catalog().unwrap()[0].key.clone();
            app.library.add(&key).unwrap();
            let chapter = app.chapters(&key).unwrap()[0].id.clone();
            app.reader
                .save_progress(key.clone(), chapter, 4, 8, 0.5)
                .unwrap();
            key
        };
        let app = Rustoon::open(dir.path(), dir.path()).unwrap();
        assert_eq!(app.library.entries().unwrap()[0].content.key, key);
        let progress = app.reader.latest_progress(&key).unwrap().unwrap();
        assert_eq!((progress.page_index, progress.page_count), (4, 8));
    }

    #[test]
    fn unknown_titles_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let app = Rustoon::open(dir.path(), dir.path()).unwrap();
        let ghost = ContentKey::new("demo", "ghost").unwrap();
        assert_eq!(app.content(&ghost), Err(CoreError::NotFound));
        assert_eq!(app.library.add(&ghost), Err(CoreError::NotFound));
    }

    #[test]
    fn a_chapter_is_read_one_page_file_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let app = Rustoon::open(dir.path(), dir.path()).unwrap();
        let key = app.catalog().unwrap()[0].key.clone();
        let chapter = app.chapters(&key).unwrap()[0].id.clone();
        assert_eq!(app.cache_size_bytes().unwrap(), 0, "listing loads nothing");
        assert_eq!(app.pages(&key, &chapter).unwrap().len(), 8);
        let first = app.page_file(&key, &chapter, 0).unwrap();
        let cached = app.cache_size_bytes().unwrap();
        assert_eq!(cached, std::fs::metadata(&first).unwrap().len());

        std::fs::write(&first, b"broken").unwrap();
        let again = app.page_file(&key, &chapter, 0).unwrap();
        assert_eq!(std::fs::metadata(again).unwrap().len(), cached);
        assert_eq!(app.page_file(&key, &chapter, 8), Err(CoreError::NotFound));
    }
}
