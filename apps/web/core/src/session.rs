//! Everything the web page can ask for. Only the offline sample source is
//! offered: the other adapters need the native network stack.

use std::sync::Arc;

use rustoon_application::{
    BackupService, ContentStore, LibraryService, ReaderService, RestoreSummary, SettingsService,
};
use rustoon_domain::{
    Chapter, Content, ContentKey, CoreError, PageSource, ReaderSettings, ReadingProgress, Result,
    SourceId,
};
use rustoon_provider_demo as demo;
use rustoon_reader::{Side, Step, adjacent_chapter, prefetch_window, step};
use serde::Serialize;

use crate::MemoryStore;

#[derive(Debug, Serialize)]
pub struct DetailsView {
    pub content: Content,
    pub chapters: Vec<Chapter>,
    pub in_library: bool,
    pub latest: Option<ReadingProgress>,
}

#[derive(Debug, Serialize)]
pub struct ChapterView {
    pub title: String,
    pub page_count: u32,
    pub page: u32,
    pub offset: f32,
    pub previous_chapter: Option<SourceId>,
    pub next_chapter: Option<SourceId>,
    pub bookmarked_pages: Vec<u32>,
}

#[derive(Debug, Serialize)]
pub struct HistoryView {
    pub content: Content,
    pub chapter_title: String,
    pub progress: ReadingProgress,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepView {
    Page { index: u32 },
    PreviousChapter,
    NextChapter,
}

pub struct Session {
    store: Arc<MemoryStore>,
    library: LibraryService<MemoryStore>,
    reader: ReaderService<MemoryStore>,
    settings: SettingsService<MemoryStore>,
    backup: BackupService<MemoryStore>,
}

impl Session {
    /// Starts from a saved snapshot, or empty.
    pub fn new(snapshot: Option<&str>) -> Result<Self> {
        let store = Arc::new(match snapshot {
            Some(json) => MemoryStore::restore(json)?,
            None => MemoryStore::default(),
        });
        Ok(Self {
            library: LibraryService::new(store.clone()),
            reader: ReaderService::new(store.clone()),
            settings: SettingsService::new(store.clone()),
            backup: BackupService::new(store.clone()),
            store,
        })
    }

    pub fn snapshot(&self) -> Result<String> {
        self.store.snapshot()
    }

    pub fn search(&self, query: &str) -> Vec<Content> {
        demo::search(query, None)
    }

    fn key(content_id: &str) -> Result<ContentKey> {
        ContentKey::new(demo::PROVIDER_ID, content_id)
    }

    /// Stores the title and its chapters, as the native apps do.
    pub fn details(&self, content_id: &str) -> Result<DetailsView> {
        let key = Self::key(content_id)?;
        let content = demo::catalog()
            .into_iter()
            .find(|c| c.key == key)
            .ok_or(CoreError::NotFound)?;
        let chapters = demo::chapters(&key);
        self.store.upsert_content(&content)?;
        self.store.replace_chapters(&key, &chapters)?;
        Ok(DetailsView {
            content,
            chapters,
            in_library: self.library.contains(&key)?,
            latest: self.reader.latest_progress(&key)?,
        })
    }

    pub fn set_in_library(&self, content_id: &str, wanted: bool) -> Result<()> {
        let key = Self::key(content_id)?;
        if wanted {
            self.details(content_id)?;
            self.library.add(&key)
        } else {
            self.library.remove(&key)
        }
    }

    pub fn library(&self) -> Result<Vec<Content>> {
        Ok(self
            .library
            .entries()?
            .into_iter()
            .map(|e| e.content)
            .collect())
    }

    pub fn history(&self) -> Result<Vec<HistoryView>> {
        let mut history = Vec::new();
        for progress in self.reader.history(100)? {
            let Some(content) = self.store.content(&progress.content)? else {
                continue;
            };
            let chapter_title = self
                .store
                .chapters(&progress.content)?
                .into_iter()
                .find(|c| c.id == progress.chapter_id)
                .map_or_else(|| progress.chapter_id.as_str().to_owned(), |c| c.title);
            history.push(HistoryView {
                content,
                chapter_title,
                progress,
            });
        }
        Ok(history)
    }

    pub fn clear_history(&self, content_id: &str) -> Result<()> {
        self.reader.clear_history(&Self::key(content_id)?)
    }

    pub fn open_chapter(&self, content_id: &str, chapter_id: &str) -> Result<ChapterView> {
        let key = Self::key(content_id)?;
        let id = SourceId::new(chapter_id)?;
        let page_count = demo::pages(&key, &id)?.len() as u32;
        let details = self.details(content_id)?;
        let saved = self.reader.progress(&key, &id)?;
        let title = details
            .chapters
            .iter()
            .find(|c| c.id == id)
            .map(|c| format!("{}, {}", details.content.title, c.title))
            .ok_or(CoreError::NotFound)?;
        Ok(ChapterView {
            title,
            page_count,
            page: saved
                .as_ref()
                .map_or(0, |p| p.page_index.min(page_count.saturating_sub(1))),
            offset: saved.as_ref().map_or(0.0, |p| p.page_offset),
            previous_chapter: adjacent_chapter(&details.chapters, &id, -1),
            next_chapter: adjacent_chapter(&details.chapters, &id, 1),
            bookmarked_pages: self
                .reader
                .bookmarks(&key)?
                .into_iter()
                .filter(|b| b.chapter_id == id)
                .map(|b| b.page_index)
                .collect(),
        })
    }

    /// PNG bytes of one page.
    pub fn page_png(&self, content_id: &str, chapter_id: &str, index: u32) -> Result<Vec<u8>> {
        let pages = demo::pages(&Self::key(content_id)?, &SourceId::new(chapter_id)?)?;
        let page = pages.get(index as usize).ok_or(CoreError::NotFound)?;
        match &page.source {
            PageSource::Generated { seed } => demo::render(seed),
            PageSource::Https { .. } => Err(CoreError::NotPermitted(
                "the web build does not download pages".into(),
            )),
        }
    }

    pub fn save_progress(
        &self,
        content_id: &str,
        chapter_id: &str,
        page: u32,
        page_count: u32,
        offset: f32,
    ) -> Result<()> {
        self.reader.save_progress(
            Self::key(content_id)?,
            SourceId::new(chapter_id)?,
            page,
            page_count,
            offset,
        )
    }

    pub fn toggle_bookmark(&self, content_id: &str, chapter_id: &str, page: u32) -> Result<bool> {
        self.reader
            .toggle_bookmark(&Self::key(content_id)?, &SourceId::new(chapter_id)?, page)
    }

    pub fn settings(&self) -> Result<ReaderSettings> {
        self.settings.reader()
    }

    pub fn save_settings(&self, settings: &ReaderSettings) -> Result<()> {
        self.settings.save_reader(settings)
    }

    /// Where a move towards the left or right edge leads with the saved settings.
    pub fn step(&self, page: u32, page_count: u32, right: bool) -> Result<StepView> {
        let settings = self.settings()?;
        let side = if right { Side::Right } else { Side::Left };
        Ok(
            match step(page, page_count, settings.mode, settings.direction, side) {
                Step::Page(index) => StepView::Page { index },
                Step::PreviousChapter => StepView::PreviousChapter,
                Step::NextChapter => StepView::NextChapter,
            },
        )
    }

    pub fn export_backup(&self) -> Result<String> {
        self.backup.export()
    }

    pub fn restore_backup(&self, json: &str) -> Result<RestoreSummary> {
        self.backup.restore(json)
    }

    /// Pages to have ready besides the current one.
    pub fn prefetch(&self, page: u32, page_count: u32) -> Vec<u32> {
        prefetch_window(page, page_count, 2, 1)
    }
}
