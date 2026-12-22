//! Composition root: wires storage, providers and use cases together.
//! The mobile facade and the desktop app both build on this type.

use std::path::Path;
use std::sync::Arc;

use rustoon_application::{ContentStore, LibraryService, ReaderService, SettingsService};
use rustoon_storage::Database;

pub use rustoon_domain::{
    Background, Bookmark, Chapter, Content, ContentKey, CoreError, FitMode, LibraryEntry, License,
    PageSource, ReaderSettings, ReadingDirection, ReadingMode, ReadingProgress, Result, SourceId,
};

pub struct Rustoon {
    db: Arc<Database>,
    pub library: LibraryService<Database>,
    pub reader: ReaderService<Database>,
    pub settings: SettingsService<Database>,
}

impl Rustoon {
    /// Opens (or creates) the database inside `data_dir`.
    pub fn open(data_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(data_dir)
            .map_err(|e| CoreError::Storage(format!("cannot create the data folder: {e}")))?;
        let db = Arc::new(Database::open(&data_dir.join("rustoon.db"))?);
        let app = Self {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_and_progress_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let key = {
            let app = Rustoon::open(dir.path()).unwrap();
            let key = app.catalog().unwrap()[0].key.clone();
            app.library.add(&key).unwrap();
            let chapter = app.chapters(&key).unwrap()[0].id.clone();
            app.reader
                .save_progress(key.clone(), chapter, 4, 8, 0.5)
                .unwrap();
            key
        };
        let app = Rustoon::open(dir.path()).unwrap();
        assert_eq!(app.library.entries().unwrap()[0].content.key, key);
        let progress = app.reader.latest_progress(&key).unwrap().unwrap();
        assert_eq!((progress.page_index, progress.page_count), (4, 8));
    }

    #[test]
    fn unknown_titles_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let app = Rustoon::open(dir.path()).unwrap();
        let ghost = ContentKey::new("demo", "ghost").unwrap();
        assert_eq!(app.content(&ghost), Err(CoreError::NotFound));
        assert_eq!(app.library.add(&ghost), Err(CoreError::NotFound));
    }
}
