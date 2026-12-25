//! The application ports kept in memory and saved as one JSON document. The
//! page stores that document in the browser's local storage.
//!
//! The behaviour has to match the SQLite store; `tests/parity.rs` checks it.

use std::cmp::Reverse;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rustoon_application::{
    BookmarkStore, ContentStore, LibraryStore, NewChapter, ProgressStore, SettingsStore,
    ShelfStore, unix_ms_now,
};
use rustoon_domain::{
    Bookmark, Chapter, Content, ContentKey, CoreError, LibraryEntry, ReaderSettings,
    ReadingProgress, ReadingStatus, Result, SourceId,
};
use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
struct State {
    version: u32,
    contents: Vec<Content>,
    chapters: Vec<Chapter>,
    library: Vec<(ContentKey, i64)>,
    /// In the order first saved, which breaks ties between equal timestamps.
    progress: Vec<ReadingProgress>,
    bookmarks: Vec<Bookmark>,
    settings: ReaderSettings,
    #[serde(default)]
    statuses: Vec<(ContentKey, ReadingStatus)>,
    #[serde(default)]
    categories: std::collections::BTreeSet<String>,
    #[serde(default)]
    title_categories: Vec<(ContentKey, String)>,
    #[serde(default)]
    read: Vec<(ContentKey, SourceId)>,
    /// Content, chapter, first seen, and whether it appeared later.
    #[serde(default)]
    chapter_log: Vec<(ContentKey, SourceId, i64, bool)>,
}

pub struct MemoryStore(Mutex<State>);

impl Default for MemoryStore {
    fn default() -> Self {
        Self(Mutex::new(State {
            version: VERSION,
            ..State::default()
        }))
    }
}

impl MemoryStore {
    /// Reads a document written by [`MemoryStore::snapshot`].
    pub fn restore(json: &str) -> Result<Self> {
        let state: State = serde_json::from_str(json)
            .map_err(|e| CoreError::InvalidInput(format!("unreadable saved data: {e}")))?;
        if state.version != VERSION {
            return Err(CoreError::InvalidInput(format!(
                "saved data has version {}, this build reads {VERSION}",
                state.version
            )));
        }
        for progress in &state.progress {
            progress.validate()?;
        }
        Ok(Self(Mutex::new(state)))
    }

    pub fn snapshot(&self) -> Result<String> {
        serde_json::to_string(&*self.lock()).map_err(|e| CoreError::Storage(e.to_string()))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ContentStore for MemoryStore {
    fn upsert_content(&self, content: &Content) -> Result<()> {
        let mut state = self.lock();
        match state.contents.iter_mut().find(|c| c.key == content.key) {
            Some(stored) => *stored = content.clone(),
            None => state.contents.push(content.clone()),
        }
        Ok(())
    }

    fn content(&self, key: &ContentKey) -> Result<Option<Content>> {
        Ok(self.lock().contents.iter().find(|c| &c.key == key).cloned())
    }

    fn replace_chapters(&self, key: &ContentKey, chapters: &[Chapter]) -> Result<()> {
        if chapters.iter().any(|c| &c.content != key) {
            return Err(CoreError::InvalidInput(
                "chapter belongs to another title".into(),
            ));
        }
        let mut state = self.lock();
        state.chapters.retain(|c| &c.content != key);
        let seen_before = state.chapter_log.iter().any(|(k, ..)| k == key);
        for chapter in chapters {
            if !state
                .chapter_log
                .iter()
                .any(|(k, id, ..)| k == key && id == &chapter.id)
            {
                let entry = (key.clone(), chapter.id.clone(), unix_ms_now(), seen_before);
                state.chapter_log.push(entry);
            }
            state
                .chapters
                .retain(|c| &c.content != key || c.id != chapter.id);
            state.chapters.push(chapter.clone());
        }
        Ok(())
    }

    fn chapters(&self, key: &ContentKey) -> Result<Vec<Chapter>> {
        let mut chapters: Vec<Chapter> = self
            .lock()
            .chapters
            .iter()
            .filter(|c| &c.content == key)
            .cloned()
            .collect();
        chapters.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        Ok(chapters)
    }
}

impl LibraryStore for MemoryStore {
    fn add_to_library(&self, key: &ContentKey, added_at_unix_ms: i64) -> Result<()> {
        let mut state = self.lock();
        if !state.library.iter().any(|(k, _)| k == key) {
            state.library.push((key.clone(), added_at_unix_ms));
        }
        Ok(())
    }

    fn remove_from_library(&self, key: &ContentKey) -> Result<()> {
        let mut state = self.lock();
        state.library.retain(|(k, _)| k != key);
        state.statuses.retain(|(k, _)| k != key);
        state.title_categories.retain(|(k, _)| k != key);
        Ok(())
    }

    fn in_library(&self, key: &ContentKey) -> Result<bool> {
        Ok(self.lock().library.iter().any(|(k, _)| k == key))
    }

    fn library(&self) -> Result<Vec<LibraryEntry>> {
        let state = self.lock();
        let mut entries: Vec<LibraryEntry> = state
            .library
            .iter()
            .filter_map(|(key, added_at_unix_ms)| {
                Some(LibraryEntry {
                    content: state.contents.iter().find(|c| &c.key == key)?.clone(),
                    added_at_unix_ms: *added_at_unix_ms,
                })
            })
            .collect();
        entries.sort_by(|a, b| {
            (Reverse(a.added_at_unix_ms), &a.content.key.content_id)
                .cmp(&(Reverse(b.added_at_unix_ms), &b.content.key.content_id))
        });
        Ok(entries)
    }
}

impl ProgressStore for MemoryStore {
    fn save_progress(&self, progress: &ReadingProgress) -> Result<()> {
        let mut state = self.lock();
        if progress.page_index + 1 >= progress.page_count {
            let mark = (progress.content.clone(), progress.chapter_id.clone());
            if !state.read.contains(&mark) {
                state.read.push(mark);
            }
        }
        let stored = state
            .progress
            .iter_mut()
            .find(|p| p.content == progress.content && p.chapter_id == progress.chapter_id);
        match stored {
            Some(stored) if progress.updated_at_unix_ms >= stored.updated_at_unix_ms => {
                *stored = progress.clone();
            }
            Some(_) => {}
            None => state.progress.push(progress.clone()),
        }
        Ok(())
    }

    fn progress(&self, key: &ContentKey, chapter_id: &SourceId) -> Result<Option<ReadingProgress>> {
        Ok(self
            .lock()
            .progress
            .iter()
            .find(|p| &p.content == key && &p.chapter_id == chapter_id)
            .cloned())
    }

    fn latest_progress(&self, key: &ContentKey) -> Result<Option<ReadingProgress>> {
        Ok(self
            .lock()
            .progress
            .iter()
            .filter(|p| &p.content == key)
            // `max_by_key` keeps the last of equal elements.
            .max_by_key(|p| p.updated_at_unix_ms)
            .cloned())
    }

    fn recent_progress(&self, limit: u32) -> Result<Vec<ReadingProgress>> {
        let state = self.lock();
        let mut newest: Vec<ReadingProgress> = Vec::new();
        let mut all: Vec<&ReadingProgress> = state.progress.iter().collect();
        all.reverse();
        all.sort_by_key(|p| Reverse(p.updated_at_unix_ms));
        for progress in all {
            if !newest.iter().any(|p| p.content == progress.content) {
                newest.push(progress.clone());
            }
        }
        newest.truncate(limit as usize);
        Ok(newest)
    }

    fn clear_history(&self, key: &ContentKey) -> Result<()> {
        self.lock().progress.retain(|p| &p.content != key);
        Ok(())
    }

    fn all_progress(&self) -> Result<Vec<ReadingProgress>> {
        let mut all = self.lock().progress.clone();
        all.sort_by(|a, b| (&a.content, &a.chapter_id).cmp(&(&b.content, &b.chapter_id)));
        Ok(all)
    }
}

impl SettingsStore for MemoryStore {
    fn reader_settings(&self) -> Result<ReaderSettings> {
        Ok(self.lock().settings.clone())
    }

    fn save_reader_settings(&self, settings: &ReaderSettings) -> Result<()> {
        self.lock().settings = settings.clone();
        Ok(())
    }
}

impl BookmarkStore for MemoryStore {
    fn add_bookmark(&self, bookmark: &Bookmark) -> Result<()> {
        let mut state = self.lock();
        let exists = state.bookmarks.iter().any(|b| {
            b.content == bookmark.content
                && b.chapter_id == bookmark.chapter_id
                && b.page_index == bookmark.page_index
        });
        if !exists {
            state.bookmarks.push(bookmark.clone());
        }
        Ok(())
    }

    fn remove_bookmark(
        &self,
        key: &ContentKey,
        chapter_id: &SourceId,
        page_index: u32,
    ) -> Result<()> {
        self.lock().bookmarks.retain(|b| {
            !(&b.content == key && &b.chapter_id == chapter_id && b.page_index == page_index)
        });
        Ok(())
    }

    fn bookmarks(&self, key: &ContentKey) -> Result<Vec<Bookmark>> {
        let mut bookmarks: Vec<Bookmark> = self
            .lock()
            .bookmarks
            .iter()
            .filter(|b| &b.content == key)
            .cloned()
            .collect();
        bookmarks.sort_by(|a, b| (&a.chapter_id, a.page_index).cmp(&(&b.chapter_id, b.page_index)));
        Ok(bookmarks)
    }

    fn all_bookmarks(&self) -> Result<Vec<Bookmark>> {
        let mut all = self.lock().bookmarks.clone();
        all.sort_by(|a, b| {
            (&a.content, &a.chapter_id, a.page_index).cmp(&(
                &b.content,
                &b.chapter_id,
                b.page_index,
            ))
        });
        Ok(all)
    }
}

impl ShelfStore for MemoryStore {
    fn reading_status(&self, key: &ContentKey) -> Result<ReadingStatus> {
        Ok(self
            .lock()
            .statuses
            .iter()
            .find(|(k, _)| k == key)
            .map_or_else(ReadingStatus::default, |(_, status)| *status))
    }

    fn set_reading_status(&self, key: &ContentKey, status: ReadingStatus) -> Result<()> {
        let mut state = self.lock();
        if !state.library.iter().any(|(k, _)| k == key) {
            return Err(CoreError::NotFound);
        }
        state.statuses.retain(|(k, _)| k != key);
        state.statuses.push((key.clone(), status));
        Ok(())
    }

    fn categories(&self) -> Result<Vec<String>> {
        let mut names: Vec<String> = self.lock().categories.iter().cloned().collect();
        names.sort_by_key(|n| n.to_ascii_lowercase());
        Ok(names)
    }

    fn create_category(&self, name: &str) -> Result<()> {
        self.lock().categories.insert(name.to_owned());
        Ok(())
    }

    fn delete_category(&self, name: &str) -> Result<()> {
        let mut state = self.lock();
        state.categories.remove(name);
        state.title_categories.retain(|(_, n)| n != name);
        Ok(())
    }

    fn title_categories(&self, key: &ContentKey) -> Result<Vec<String>> {
        let mut names: Vec<String> = self
            .lock()
            .title_categories
            .iter()
            .filter(|(k, _)| k == key)
            .map(|(_, name)| name.clone())
            .collect();
        names.sort_by_key(|n| n.to_ascii_lowercase());
        Ok(names)
    }

    fn set_title_categories(&self, key: &ContentKey, names: &[String]) -> Result<()> {
        let mut state = self.lock();
        if !names.is_empty() && !state.library.iter().any(|(k, _)| k == key) {
            return Err(CoreError::NotFound);
        }
        state.title_categories.retain(|(k, _)| k != key);
        for name in names {
            state.categories.insert(name.clone());
            let entry = (key.clone(), name.clone());
            if !state.title_categories.contains(&entry) {
                state.title_categories.push(entry);
            }
        }
        Ok(())
    }

    fn set_read(&self, key: &ContentKey, chapters: &[SourceId], read: bool) -> Result<()> {
        let mut state = self.lock();
        state
            .read
            .retain(|(k, id)| k != key || !chapters.contains(id));
        if read {
            for chapter in chapters {
                let mark = (key.clone(), chapter.clone());
                if !state.read.contains(&mark) {
                    state.read.push(mark);
                }
            }
        }
        Ok(())
    }

    fn read_chapters(&self, key: &ContentKey) -> Result<Vec<SourceId>> {
        let mut ids: Vec<SourceId> = self
            .lock()
            .read
            .iter()
            .filter(|(k, _)| k == key)
            .map(|(_, id)| id.clone())
            .collect();
        ids.sort();
        Ok(ids)
    }

    fn new_chapters(&self, limit: u32) -> Result<Vec<NewChapter>> {
        let state = self.lock();
        let mut found: Vec<(i64, u32, NewChapter)> = state
            .chapter_log
            .iter()
            .filter(|(key, _, _, is_new)| *is_new && state.library.iter().any(|(k, _)| k == key))
            .filter_map(|(key, id, at, _)| {
                let chapter = state
                    .chapters
                    .iter()
                    .find(|c| &c.content == key && &c.id == id)?;
                let new = NewChapter {
                    content: key.clone(),
                    chapter_id: id.clone(),
                    found_at_unix_ms: *at,
                };
                Some((*at, chapter.order, new))
            })
            .collect();
        found.sort_by_key(|(at, order, _)| Reverse((*at, *order)));
        Ok(found
            .into_iter()
            .take(limit as usize)
            .map(|(_, _, new)| new)
            .collect())
    }
}
