use std::path::PathBuf;
use std::sync::Arc;

use rustoon_core::{Rustoon, SourceId};

use crate::types::{ApiError, ChapterInfo, ContentInfo, ContentRef, Progress, ReaderSettings};

/// The application as seen by Kotlin and Swift. Every method does disk work,
/// so call it off the UI thread.
#[derive(uniffi::Object)]
pub struct RustoonCore {
    app: Rustoon,
}

#[uniffi::export]
impl RustoonCore {
    #[uniffi::constructor]
    pub fn open(data_dir: String, cache_dir: String) -> Result<Arc<Self>, ApiError> {
        let app = Rustoon::open(&PathBuf::from(data_dir), &PathBuf::from(cache_dir))?;
        Ok(Arc::new(Self { app }))
    }

    pub fn catalog(&self) -> Result<Vec<ContentInfo>, ApiError> {
        Ok(self.app.catalog()?.into_iter().map(Into::into).collect())
    }

    pub fn details(&self, content: ContentRef) -> Result<ContentInfo, ApiError> {
        Ok(self.app.content(&content.key()?)?.into())
    }

    pub fn chapters(&self, content: ContentRef) -> Result<Vec<ChapterInfo>, ApiError> {
        let chapters = self.app.chapters(&content.key()?)?;
        Ok(chapters.into_iter().map(Into::into).collect())
    }

    pub fn library(&self) -> Result<Vec<ContentInfo>, ApiError> {
        let entries = self.app.library.entries()?;
        Ok(entries.into_iter().map(|e| e.content.into()).collect())
    }

    pub fn is_in_library(&self, content: ContentRef) -> Result<bool, ApiError> {
        Ok(self.app.library.contains(&content.key()?)?)
    }

    pub fn set_in_library(&self, content: ContentRef, saved: bool) -> Result<(), ApiError> {
        let key = content.key()?;
        if saved {
            self.app.library.add(&key)?;
        } else {
            self.app.library.remove(&key)?;
        }
        Ok(())
    }

    pub fn save_progress(
        &self,
        content: ContentRef,
        chapter_id: String,
        page_index: u32,
        page_count: u32,
        page_offset: f32,
    ) -> Result<(), ApiError> {
        self.app.reader.save_progress(
            content.key()?,
            SourceId::new(chapter_id)?,
            page_index,
            page_count,
            page_offset,
        )?;
        Ok(())
    }

    pub fn progress(
        &self,
        content: ContentRef,
        chapter_id: String,
    ) -> Result<Option<Progress>, ApiError> {
        let progress = self
            .app
            .reader
            .progress(&content.key()?, &SourceId::new(chapter_id)?)?;
        Ok(progress.map(Into::into))
    }

    pub fn page_count(&self, content: ContentRef, chapter_id: String) -> Result<u32, ApiError> {
        let pages = self
            .app
            .pages(&content.key()?, &SourceId::new(chapter_id)?)?;
        Ok(u32::try_from(pages.len()).unwrap_or(u32::MAX))
    }

    /// Path of the page image inside the cache folder given to `open`.
    pub fn page_file(
        &self,
        content: ContentRef,
        chapter_id: String,
        index: u32,
    ) -> Result<String, ApiError> {
        let path = self
            .app
            .page_file(&content.key()?, &SourceId::new(chapter_id)?, index)?;
        Ok(path.to_string_lossy().into_owned())
    }

    pub fn discard_page_file(
        &self,
        content: ContentRef,
        chapter_id: String,
        index: u32,
    ) -> Result<(), ApiError> {
        self.app
            .discard_page_file(&content.key()?, &SourceId::new(chapter_id)?, index)?;
        Ok(())
    }

    pub fn cover_file(&self, content: ContentRef) -> Result<Option<String>, ApiError> {
        let path = self.app.cover_file(&content.key()?)?;
        Ok(path.map(|p| p.to_string_lossy().into_owned()))
    }

    pub fn adjacent_chapter(
        &self,
        content: ContentRef,
        chapter_id: String,
        delta: i32,
    ) -> Result<Option<String>, ApiError> {
        let chapters = self.app.chapters(&content.key()?)?;
        let found = rustoon_core::adjacent_chapter(&chapters, &SourceId::new(chapter_id)?, delta);
        Ok(found.map(Into::into))
    }

    pub fn reader_settings(&self) -> Result<ReaderSettings, ApiError> {
        Ok(self.app.settings.reader()?.into())
    }

    pub fn save_reader_settings(&self, settings: ReaderSettings) -> Result<(), ApiError> {
        self.app.settings.save_reader(&settings.into())?;
        Ok(())
    }

    pub fn latest_progress(&self, content: ContentRef) -> Result<Option<Progress>, ApiError> {
        Ok(self
            .app
            .reader
            .latest_progress(&content.key()?)?
            .map(Into::into))
    }
}
