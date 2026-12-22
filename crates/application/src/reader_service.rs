use std::sync::Arc;

use rustoon_domain::{Bookmark, ContentKey, CoreError, ReadingProgress, Result, SourceId};

use crate::{BookmarkStore, ContentStore, ProgressStore, unix_ms_now};

pub struct ReaderService<S> {
    store: Arc<S>,
}

impl<S: ContentStore + ProgressStore + BookmarkStore> ReaderService<S> {
    pub fn new(store: Arc<S>) -> Self {
        Self { store }
    }

    pub fn save_progress(
        &self,
        content: ContentKey,
        chapter_id: SourceId,
        page_index: u32,
        page_count: u32,
        page_offset: f32,
    ) -> Result<()> {
        if self.store.content(&content)?.is_none() {
            return Err(CoreError::NotFound);
        }
        let progress = ReadingProgress {
            content,
            chapter_id,
            page_index,
            page_count,
            page_offset,
            updated_at_unix_ms: unix_ms_now(),
        };
        progress.validate()?;
        self.store.save_progress(&progress)
    }

    pub fn progress(
        &self,
        content: &ContentKey,
        chapter_id: &SourceId,
    ) -> Result<Option<ReadingProgress>> {
        self.store.progress(content, chapter_id)
    }

    pub fn latest_progress(&self, content: &ContentKey) -> Result<Option<ReadingProgress>> {
        self.store.latest_progress(content)
    }

    pub fn history(&self, limit: u32) -> Result<Vec<ReadingProgress>> {
        self.store.recent_progress(limit.min(500))
    }

    pub fn clear_history(&self, content: &ContentKey) -> Result<()> {
        self.store.clear_history(content)
    }

    /// Adds the bookmark, or removes it when it already exists. Returns the new state.
    pub fn toggle_bookmark(
        &self,
        content: &ContentKey,
        chapter_id: &SourceId,
        page_index: u32,
    ) -> Result<bool> {
        let exists = self
            .store
            .bookmarks(content)?
            .iter()
            .any(|b| &b.chapter_id == chapter_id && b.page_index == page_index);
        if exists {
            self.store
                .remove_bookmark(content, chapter_id, page_index)?;
        } else {
            self.store.add_bookmark(&Bookmark {
                content: content.clone(),
                chapter_id: chapter_id.clone(),
                page_index,
                created_at_unix_ms: unix_ms_now(),
            })?;
        }
        Ok(!exists)
    }

    pub fn bookmarks(&self, content: &ContentKey) -> Result<Vec<Bookmark>> {
        self.store.bookmarks(content)
    }
}
