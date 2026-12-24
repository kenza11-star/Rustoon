use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustoon_core::{ProviderId, Rustoon, SourceId};

use crate::types::{
    ApiError, BrowseResult, ChapterInfo, ContentInfo, ContentRef, DownloadStatus, HistoryEntry,
    Progress, ProviderInfo, ReaderSettings, RestoreSummary,
};

/// The application as seen by Kotlin and Swift. Synchronous methods do disk
/// work, so call them off the UI thread. Cancelling an async call cancels its
/// network transfer.
#[derive(uniffi::Object)]
pub struct RustoonCore {
    app: Rustoon,
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[uniffi::export(async_runtime = "tokio")]
impl RustoonCore {
    #[uniffi::constructor]
    pub fn open(data_dir: String, cache_dir: String) -> Result<Arc<Self>, ApiError> {
        let app = Rustoon::open(&PathBuf::from(data_dir), &PathBuf::from(cache_dir))?;
        Ok(Arc::new(Self { app }))
    }

    pub fn providers(&self) -> Result<Vec<ProviderInfo>, ApiError> {
        Ok(self.app.providers()?.into_iter().map(Into::into).collect())
    }

    pub async fn check_provider(&self, provider_id: String) -> Result<ProviderInfo, ApiError> {
        Ok(self
            .app
            .check_provider(&ProviderId::new(provider_id)?)
            .await?
            .into())
    }

    pub fn set_provider_enabled(&self, provider_id: String, enabled: bool) -> Result<(), ApiError> {
        self.app
            .set_provider_enabled(&ProviderId::new(provider_id)?, enabled)?;
        Ok(())
    }

    pub async fn search(
        &self,
        provider_id: Option<String>,
        query: String,
        language: Option<String>,
    ) -> Result<BrowseResult, ApiError> {
        let provider = provider_id.map(ProviderId::new).transpose()?;
        let outcome = self
            .app
            .search(provider.as_ref(), &query, language.as_deref())
            .await?;
        Ok(outcome.into())
    }

    pub async fn details(&self, content: ContentRef) -> Result<ContentInfo, ApiError> {
        Ok(self.app.details(&content.key()?).await?.into())
    }

    pub async fn chapters(&self, content: ContentRef) -> Result<Vec<ChapterInfo>, ApiError> {
        let chapters = self.app.chapters(&content.key()?).await?;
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

    pub fn latest_progress(&self, content: ContentRef) -> Result<Option<Progress>, ApiError> {
        Ok(self
            .app
            .reader
            .latest_progress(&content.key()?)?
            .map(Into::into))
    }

    pub async fn page_count(
        &self,
        content: ContentRef,
        chapter_id: String,
    ) -> Result<u32, ApiError> {
        let pages = self
            .app
            .pages(&content.key()?, &SourceId::new(chapter_id)?)
            .await?;
        Ok(u32::try_from(pages.len()).unwrap_or(u32::MAX))
    }

    /// Path of the page image inside the cache folder given to `open`.
    pub async fn page_file(
        &self,
        content: ContentRef,
        chapter_id: String,
        index: u32,
    ) -> Result<String, ApiError> {
        let path = self
            .app
            .page_file(&content.key()?, &SourceId::new(chapter_id)?, index)
            .await?;
        Ok(path_string(&path))
    }

    pub async fn discard_page_file(
        &self,
        content: ContentRef,
        chapter_id: String,
        index: u32,
    ) -> Result<(), ApiError> {
        self.app
            .discard_page_file(&content.key()?, &SourceId::new(chapter_id)?, index)
            .await?;
        Ok(())
    }

    pub async fn cover_file(&self, content: ContentRef) -> Result<Option<String>, ApiError> {
        let path = self.app.cover_file(&content.key()?).await?;
        Ok(path.as_deref().map(path_string))
    }

    pub fn adjacent_chapter(
        &self,
        content: ContentRef,
        chapter_id: String,
        delta: i32,
    ) -> Result<Option<String>, ApiError> {
        let chapters = self.app.stored_chapters(&content.key()?)?;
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

    /// Recently read titles, newest first.
    pub fn history(&self, limit: u32) -> Result<Vec<HistoryEntry>, ApiError> {
        Ok(self
            .app
            .history(limit)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    pub fn clear_history(&self, content: ContentRef) -> Result<(), ApiError> {
        self.app.reader.clear_history(&content.key()?)?;
        Ok(())
    }

    /// Returns whether the page is bookmarked afterwards.
    pub fn toggle_bookmark(
        &self,
        content: ContentRef,
        chapter_id: String,
        page_index: u32,
    ) -> Result<bool, ApiError> {
        Ok(self.app.reader.toggle_bookmark(
            &content.key()?,
            &SourceId::new(chapter_id)?,
            page_index,
        )?)
    }

    pub fn bookmarked_pages(
        &self,
        content: ContentRef,
        chapter_id: String,
    ) -> Result<Vec<u32>, ApiError> {
        let chapter = SourceId::new(chapter_id)?;
        let bookmarks = self.app.reader.bookmarks(&content.key()?)?;
        Ok(bookmarks
            .into_iter()
            .filter(|b| b.chapter_id == chapter)
            .map(|b| b.page_index)
            .collect())
    }

    pub async fn download_chapter(
        &self,
        content: ContentRef,
        chapter_id: String,
    ) -> Result<DownloadStatus, ApiError> {
        let job = self
            .app
            .download_chapter(&content.key()?, &SourceId::new(chapter_id)?)
            .await?;
        Ok(job.into())
    }

    pub async fn remove_download(
        &self,
        content: ContentRef,
        chapter_id: String,
    ) -> Result<(), ApiError> {
        self.app
            .remove_download(&content.key()?, &SourceId::new(chapter_id)?)
            .await?;
        Ok(())
    }

    /// Download state of every chapter of one title that has any.
    pub fn download_statuses(&self, content: ContentRef) -> Result<Vec<DownloadStatus>, ApiError> {
        let key = content.key()?;
        let jobs = self.app.downloads()?;
        Ok(jobs
            .into_iter()
            .filter(|j| j.content == key)
            .map(Into::into)
            .collect())
    }

    /// The library, history, bookmarks and settings as a JSON document.
    pub fn export_backup(&self) -> Result<String, ApiError> {
        Ok(self.app.backup.export()?)
    }

    /// Merges a backup into the stored data. Nothing is deleted.
    pub fn restore_backup(&self, backup: String) -> Result<RestoreSummary, ApiError> {
        Ok(self.app.backup.restore(&backup)?.into())
    }

    pub fn cache_size_bytes(&self) -> Result<u64, ApiError> {
        Ok(self.app.cache_size_bytes()?)
    }

    pub fn clear_cache(&self) -> Result<(), ApiError> {
        self.app.clear_cache()?;
        Ok(())
    }
}
