//! What the screens beyond the reader need: the library with its reading
//! state, new chapters, discovery, the home feed and moving a title between
//! sources. Everything is derived from what sources and the user provided.

use std::collections::{BTreeSet, HashMap, HashSet};

use rustoon_application::{ContentStore, LibraryStore, ProgressStore, ShelfStore};

use crate::{
    Chapter, Content, ContentKey, ContentType, CoreError, DownloadJob, HistoryItem, ProviderId,
    ReadingStatus, Result, Rustoon, SearchFailure, SourceId,
};

/// A title in the library.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfItem {
    pub content: Content,
    pub status: ReadingStatus,
    pub categories: Vec<String>,
    pub chapter_count: u32,
    pub unread_count: u32,
    /// An unread chapter appeared since the title was first listed.
    pub has_new: bool,
    pub added_at_unix_ms: i64,
    pub last_read_unix_ms: Option<i64>,
}

/// A chapter that appeared for a title in the library.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateItem {
    pub content: Content,
    pub chapter: Chapter,
    /// When this app first saw it, which is not the publication date.
    pub found_at_unix_ms: i64,
    pub read: bool,
    pub download: Option<DownloadJob>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshFailure {
    pub content: ContentKey,
    pub error: CoreError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshReport {
    pub checked: u32,
    pub new_chapters: u32,
    pub failures: Vec<RefreshFailure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortOrder {
    /// The order the sources answered in.
    #[default]
    Source,
    TitleAscending,
    TitleDescending,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiscoverFilter {
    pub provider: Option<ProviderId>,
    pub language: Option<String>,
    pub genre: Option<String>,
    pub content_type: Option<ContentType>,
    pub sort: SortOrder,
}

#[derive(Debug, Clone)]
pub struct Discovery {
    pub results: Vec<Content>,
    pub failures: Vec<SearchFailure>,
    /// Filter choices that exist in the unfiltered results.
    pub languages: Vec<String>,
    pub genres: Vec<String>,
    pub content_types: Vec<ContentType>,
}

#[derive(Debug, Clone)]
pub struct HomeFeed {
    pub continue_reading: Vec<HistoryItem>,
    pub featured: Option<Content>,
    /// Library titles with a new, unread chapter.
    pub recently_updated: Vec<Content>,
    /// Titles of the enabled sources, one edition each.
    pub catalog: Vec<Content>,
    /// Catalog titles the user has not added yet.
    pub recommended: Vec<Content>,
    pub failures: Vec<SearchFailure>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DownloadItem {
    pub job: DownloadJob,
    pub content: Content,
    pub chapter_title: String,
}

/// Keeps one edition of a title that a source offers in several languages.
fn one_edition(results: Vec<Content>, preferred: Option<&str>) -> Vec<Content> {
    let rank = |c: &Content| match c.language.as_deref() {
        l if l.is_some() && l == preferred => 0,
        Some("en") => 1,
        _ => 2,
    };
    let edition = |c: &Content| {
        (c.meta.available_languages.len() > 1).then(|| {
            (
                c.key.provider_id.clone(),
                c.authors.clone(),
                c.meta.content_type,
            )
        })
    };
    let mut kept: Vec<Content> = Vec::new();
    let mut seen = HashMap::new();
    for content in results {
        match edition(&content) {
            Some(id) => {
                if let Some(&at) = seen.get(&id) {
                    if rank(&content) < rank(&kept[at]) {
                        kept[at] = content;
                    }
                } else {
                    seen.insert(id, kept.len());
                    kept.push(content);
                }
            }
            None => kept.push(content),
        }
    }
    kept
}

impl Rustoon {
    pub fn shelf(&self) -> Result<Vec<ShelfItem>> {
        let new: HashSet<(ContentKey, SourceId)> = self
            .db
            .new_chapters(u32::MAX)?
            .into_iter()
            .map(|n| (n.content, n.chapter_id))
            .collect();
        let mut items = Vec::new();
        for entry in self.db.library()? {
            let content = entry.content;
            let key = content.key.clone();
            let chapters = self.db.chapters(&key)?;
            let read: HashSet<SourceId> = self.db.read_chapters(&key)?.into_iter().collect();
            let unread: Vec<_> = chapters.iter().filter(|c| !read.contains(&c.id)).collect();
            items.push(ShelfItem {
                status: self.db.reading_status(&key)?,
                categories: self.db.title_categories(&key)?,
                chapter_count: chapters.len() as u32,
                unread_count: unread.len() as u32,
                has_new: unread
                    .iter()
                    .any(|c| new.contains(&(key.clone(), c.id.clone()))),
                added_at_unix_ms: entry.added_at_unix_ms,
                last_read_unix_ms: self.db.latest_progress(&key)?.map(|p| p.updated_at_unix_ms),
                content,
            });
        }
        Ok(items)
    }

    pub fn reading_status(&self, key: &ContentKey) -> Result<ReadingStatus> {
        self.db.reading_status(key)
    }

    /// Sets where the reader stands. Completing a title also marks its listed
    /// chapters as read. The title is added to the library if needed.
    pub fn set_reading_status(&self, key: &ContentKey, status: ReadingStatus) -> Result<()> {
        self.library.add(key)?;
        self.db.set_reading_status(key, status)?;
        if status == ReadingStatus::Completed {
            let all: Vec<_> = self.db.chapters(key)?.into_iter().map(|c| c.id).collect();
            self.db.set_read(key, &all, true)?;
        }
        Ok(())
    }

    pub fn categories(&self) -> Result<Vec<String>> {
        self.db.categories()
    }

    pub fn create_category(&self, name: &str) -> Result<()> {
        self.db.create_category(&category_name(name)?)
    }

    pub fn delete_category(&self, name: &str) -> Result<()> {
        self.db.delete_category(name)
    }

    pub fn title_categories(&self, key: &ContentKey) -> Result<Vec<String>> {
        self.db.title_categories(key)
    }

    /// Replaces the categories of a title, adding it to the library if needed.
    pub fn set_title_categories(&self, key: &ContentKey, names: &[String]) -> Result<()> {
        let names = names
            .iter()
            .map(|n| category_name(n))
            .collect::<Result<Vec<_>>>()?;
        self.library.add(key)?;
        self.db.set_title_categories(key, &names)
    }

    pub fn read_chapters(&self, key: &ContentKey) -> Result<Vec<SourceId>> {
        self.db.read_chapters(key)
    }

    pub fn set_chapters_read(
        &self,
        key: &ContentKey,
        chapters: &[SourceId],
        read: bool,
    ) -> Result<()> {
        if self.db.content(key)?.is_none() {
            return Err(CoreError::NotFound);
        }
        self.db.set_read(key, chapters, read)
    }

    /// Asks the sources of all library titles for their current chapter lists.
    pub async fn refresh_library(&self) -> Result<RefreshReport> {
        let before: HashSet<(ContentKey, SourceId)> = self
            .db
            .new_chapters(u32::MAX)?
            .into_iter()
            .map(|n| (n.content, n.chapter_id))
            .collect();
        let mut report = RefreshReport {
            checked: 0,
            new_chapters: 0,
            failures: Vec::new(),
        };
        for entry in self.db.library()? {
            let key = entry.content.key;
            if !self.enabled(&key.provider_id)? {
                continue;
            }
            report.checked += 1;
            match self
                .providers
                .chapters(&key.provider_id, &key.content_id)
                .await
            {
                Ok(chapters) => self.db.replace_chapters(&key, &chapters)?,
                Err(error) => report.failures.push(RefreshFailure {
                    content: key,
                    error,
                }),
            }
        }
        report.new_chapters = self
            .db
            .new_chapters(u32::MAX)?
            .into_iter()
            .filter(|n| !before.contains(&(n.content.clone(), n.chapter_id.clone())))
            .count() as u32;
        Ok(report)
    }

    /// New chapters of library titles, newest first.
    pub fn updates(&self, limit: u32) -> Result<Vec<UpdateItem>> {
        let mut items = Vec::new();
        for new in self.db.new_chapters(limit.min(500))? {
            let Some(content) = self.db.content(&new.content)? else {
                continue;
            };
            let Some(chapter) = self
                .db
                .chapters(&new.content)?
                .into_iter()
                .find(|c| c.id == new.chapter_id)
            else {
                continue;
            };
            items.push(UpdateItem {
                read: self.db.read_chapters(&new.content)?.contains(&chapter.id),
                download: self.download_status(&new.content, &chapter.id)?,
                found_at_unix_ms: new.found_at_unix_ms,
                content,
                chapter,
            });
        }
        Ok(items)
    }

    /// Searches the sources and narrows the answers. An empty query lists what
    /// the sources offer.
    pub async fn discover(&self, query: &str, filter: &DiscoverFilter) -> Result<Discovery> {
        let outcome = self.search(filter.provider.as_ref(), query, None).await?;
        let languages: BTreeSet<_> = outcome
            .results
            .iter()
            .filter_map(|c| c.language.clone())
            .collect();
        let genres: BTreeSet<_> = outcome
            .results
            .iter()
            .flat_map(|c| c.meta.genres.clone())
            .collect();
        let content_types: BTreeSet<_> = outcome
            .results
            .iter()
            .filter_map(|c| c.meta.content_type)
            .collect();
        let mut results: Vec<Content> = outcome
            .results
            .into_iter()
            .filter(|c| filter.language.is_none() || c.language == filter.language)
            .filter(|c| {
                filter
                    .genre
                    .as_ref()
                    .is_none_or(|g| c.meta.genres.contains(g))
            })
            .filter(|c| {
                filter
                    .content_type
                    .is_none_or(|t| c.meta.content_type == Some(t))
            })
            .collect();
        match filter.sort {
            SortOrder::Source => {}
            SortOrder::TitleAscending => results.sort_by_key(|c| c.title.to_lowercase()),
            SortOrder::TitleDescending => {
                results.sort_by_key(|c| std::cmp::Reverse(c.title.to_lowercase()));
            }
        }
        Ok(Discovery {
            results,
            failures: outcome.failures,
            languages: languages.into_iter().collect(),
            genres: genres.into_iter().collect(),
            content_types: content_types.into_iter().collect(),
        })
    }

    /// What the home screen shows, preferring editions in `language`.
    pub async fn home(&self, language: Option<&str>) -> Result<HomeFeed> {
        let outcome = self.search(None, "", None).await?;
        let mut catalog = one_edition(outcome.results, language);
        // Real sources come before the bundled samples.
        catalog.sort_by_key(|c| c.key.provider_id.as_str() == rustoon_provider_demo::PROVIDER_ID);
        let shelf = self.shelf()?;
        let recommended = catalog
            .iter()
            .filter(|c| {
                !shelf.iter().any(|s| {
                    s.content.key.provider_id == c.key.provider_id && s.content.title == c.title
                })
            })
            .cloned()
            .collect();
        Ok(HomeFeed {
            continue_reading: self.history(10)?,
            featured: catalog.iter().find(|c| c.cover.is_some()).cloned(),
            recently_updated: shelf
                .iter()
                .filter(|s| s.has_new)
                .map(|s| s.content.clone())
                .collect(),
            catalog,
            recommended,
            failures: outcome.failures,
        })
    }

    /// Moves a library title to another title, usually on another source or in
    /// another language. Status, categories, read marks and the reading place
    /// follow by chapter position.
    pub async fn migrate(&self, from: &ContentKey, to: &ContentKey) -> Result<()> {
        if !self.library.contains(from)? {
            return Err(CoreError::NotFound);
        }
        if from == to {
            return Ok(());
        }
        let target = self.chapters(to).await?;
        if target.is_empty() {
            return Err(CoreError::NotFound);
        }
        let source = self.db.chapters(from)?;
        let matching = |id: &SourceId| {
            let at = source.iter().position(|c| &c.id == id)?;
            target.get(at).map(|c| c.id.clone())
        };
        let read: Vec<_> = self
            .db
            .read_chapters(from)?
            .iter()
            .filter_map(matching)
            .collect();
        self.library.add(to)?;
        self.db
            .set_reading_status(to, self.db.reading_status(from)?)?;
        self.db
            .set_title_categories(to, &self.db.title_categories(from)?)?;
        self.db.set_read(to, &read, true)?;
        if let Some(mut progress) = self.db.latest_progress(from)?
            && let Some(chapter) = matching(&progress.chapter_id)
        {
            progress.content = to.clone();
            progress.chapter_id = chapter;
            self.db.save_progress(&progress)?;
        }
        self.library.remove(from)
    }

    /// Saved and unfinished downloads with the titles they belong to.
    pub fn download_items(&self) -> Result<Vec<DownloadItem>> {
        let mut items = Vec::new();
        for job in self.downloads()? {
            let Some(content) = self.db.content(&job.content)? else {
                continue;
            };
            let chapter_title = self
                .db
                .chapters(&job.content)?
                .into_iter()
                .find(|c| c.id == job.chapter_id)
                .map_or_else(|| job.chapter_id.as_str().to_owned(), |c| c.title);
            items.push(DownloadItem {
                job,
                content,
                chapter_title,
            });
        }
        Ok(items)
    }

    /// Space taken by downloaded pages.
    pub fn offline_size_bytes(&self) -> u64 {
        std::fs::read_dir(&self.offline_dir).map_or(0, |entries| {
            entries
                .filter_map(std::result::Result::ok)
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .sum()
        })
    }
}

fn category_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err(CoreError::InvalidInput(
            "a category name has 1 to 40 characters".into(),
        ));
    }
    Ok(name.to_owned())
}
