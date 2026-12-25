//! Backup and restore of what the user created, as one JSON document.
//!
//! Restoring merges and never deletes, so it can be repeated or interrupted and
//! run again. Page images, downloads and source switches are not included.

use std::collections::BTreeMap;
use std::sync::Arc;

use rustoon_domain::{
    Bookmark, Chapter, Content, ContentKey, CoreError, ReaderSettings, ReadingProgress,
    ReadingStatus, Result, SourceId,
};
use serde::{Deserialize, Serialize};

use crate::{
    BookmarkStore, ContentStore, LibraryStore, ProgressStore, SettingsStore, ShelfStore,
    unix_ms_now,
};

const FORMAT: &str = "rustoon-backup";
const VERSION: u32 = 1;
/// Far above any real library; a larger file is not one of ours.
pub const MAX_BACKUP_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
struct Backup {
    format: String,
    version: u32,
    created_at_unix_ms: i64,
    settings: ReaderSettings,
    titles: Vec<TitleBackup>,
    #[serde(default)]
    categories: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TitleBackup {
    content: Content,
    chapters: Vec<Chapter>,
    added_to_library_unix_ms: Option<i64>,
    progress: Vec<ReadingProgress>,
    bookmarks: Vec<Bookmark>,
    #[serde(default)]
    status: ReadingStatus,
    #[serde(default)]
    title_categories: Vec<String>,
    #[serde(default)]
    read_chapters: Vec<SourceId>,
}

/// What a backup contained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RestoreSummary {
    pub titles: u32,
    pub progress: u32,
    pub bookmarks: u32,
}

pub struct BackupService<S> {
    store: Arc<S>,
}

fn invalid(reason: impl Into<String>) -> CoreError {
    CoreError::InvalidInput(reason.into())
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl<S> BackupService<S>
where
    S: ContentStore + LibraryStore + ProgressStore + SettingsStore + BookmarkStore + ShelfStore,
{
    pub fn new(store: Arc<S>) -> Self {
        Self { store }
    }

    pub fn export(&self) -> Result<String> {
        let mut titles: BTreeMap<ContentKey, TitleBackup> = BTreeMap::new();
        let empty = |content: Content| TitleBackup {
            content,
            chapters: Vec::new(),
            added_to_library_unix_ms: None,
            progress: Vec::new(),
            bookmarks: Vec::new(),
            status: ReadingStatus::default(),
            title_categories: Vec::new(),
            read_chapters: Vec::new(),
        };
        for entry in self.store.library()? {
            let mut title = empty(entry.content);
            title.added_to_library_unix_ms = Some(entry.added_at_unix_ms);
            titles.insert(title.content.key.clone(), title);
        }
        let progress = self.store.all_progress()?;
        let bookmarks = self.store.all_bookmarks()?;
        let others = progress
            .iter()
            .map(|p| &p.content)
            .chain(bookmarks.iter().map(|b| &b.content));
        for key in others {
            if !titles.contains_key(key)
                && let Some(content) = self.store.content(key)?
            {
                titles.insert(key.clone(), empty(content));
            }
        }
        for progress in progress {
            if let Some(title) = titles.get_mut(&progress.content) {
                title.progress.push(progress);
            }
        }
        for bookmark in bookmarks {
            if let Some(title) = titles.get_mut(&bookmark.content) {
                title.bookmarks.push(bookmark);
            }
        }
        for (key, title) in &mut titles {
            title.chapters = self.store.chapters(key)?;
            title.status = self.store.reading_status(key)?;
            title.title_categories = self.store.title_categories(key)?;
            title.read_chapters = self.store.read_chapters(key)?;
        }
        serde_json::to_string(&Backup {
            format: FORMAT.into(),
            version: VERSION,
            created_at_unix_ms: unix_ms_now(),
            settings: self.store.reader_settings()?,
            titles: titles.into_values().collect(),
            categories: self.store.categories()?,
        })
        .map_err(|e| CoreError::Storage(format!("cannot write the backup: {e}")))
    }

    /// Merges a backup into the store. The whole document is checked before
    /// anything is written.
    pub fn restore(&self, json: &str) -> Result<RestoreSummary> {
        let backup = parse(json)?;
        let mut summary = RestoreSummary {
            titles: count(backup.titles.len()),
            progress: 0,
            bookmarks: 0,
        };
        for title in backup.titles {
            let key = title.content.key.clone();
            if self.store.content(&key)?.is_none() {
                let mut content = title.content;
                // A file cannot grant a permission. The source sets it again
                // the next time the title is fetched.
                content.license.allows_offline = false;
                self.store.upsert_content(&content)?;
            }
            if self.store.chapters(&key)?.is_empty() {
                self.store.replace_chapters(&key, &title.chapters)?;
            }
            if let Some(added) = title.added_to_library_unix_ms {
                // What is on the device now wins over the file.
                let known = self.store.in_library(&key)?;
                self.store.add_to_library(&key, added)?;
                if !known {
                    self.store.set_reading_status(&key, title.status)?;
                    self.store
                        .set_title_categories(&key, &title.title_categories)?;
                }
            }
            for progress in &title.progress {
                self.store.save_progress(progress)?;
                summary.progress += 1;
            }
            self.store.set_read(&key, &title.read_chapters, true)?;
            for bookmark in &title.bookmarks {
                self.store.add_bookmark(bookmark)?;
                summary.bookmarks += 1;
            }
        }
        for category in &backup.categories {
            self.store.create_category(category)?;
        }
        self.store.save_reader_settings(&backup.settings)?;
        Ok(summary)
    }
}

fn parse(json: &str) -> Result<Backup> {
    if json.len() > MAX_BACKUP_BYTES {
        return Err(invalid("the file is too large to be a backup"));
    }
    let backup: Backup =
        serde_json::from_str(json).map_err(|e| invalid(format!("not a backup: {e}")))?;
    if backup.format != FORMAT {
        return Err(invalid("not a Rustoon backup"));
    }
    if backup.version != VERSION {
        return Err(invalid(format!(
            "backup version {} is not supported",
            backup.version
        )));
    }
    for title in &backup.titles {
        let key = &title.content.key;
        let foreign = title.chapters.iter().any(|c| &c.content != key)
            || title.progress.iter().any(|p| &p.content != key)
            || title.bookmarks.iter().any(|b| &b.content != key);
        if foreign {
            return Err(invalid("an entry is filed under the wrong title"));
        }
        for progress in &title.progress {
            progress.validate()?;
        }
    }
    Ok(backup)
}
