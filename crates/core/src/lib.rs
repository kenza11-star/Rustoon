//! Composition root: wires storage, providers and use cases together.
//! The mobile facade and the desktop app both build on this type.

mod links;
mod offline;
mod shelf;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rustoon_application::{
    BackupService, ContentStore, LibraryService, PageListStore, ProviderStateStore, ReaderService,
    SettingsService,
};
use rustoon_cache::{FileCache, cache_key};
use rustoon_provider_api::{Provider, ProviderManifest};
use rustoon_provider_manager::ProviderManager;
use rustoon_storage::Database;

pub use links::{LinkedSource, linked_sources};
pub use rustoon_application::{DownloadJob, RestoreSummary};
pub use rustoon_domain::{
    Background, Bookmark, Chapter, Content, ContentKey, ContentMeta, ContentType, CoreError,
    FitMode, LibraryEntry, License, PageRef, PageSource, ProviderId, PublicationStatus,
    ReaderSettings, ReadingDirection, ReadingMode, ReadingProgress, ReadingStatus, Result,
    SourceId,
};
pub use rustoon_provider_api::{Capability, ContentCategory, PROVIDER_API_VERSION, SourceKind};
pub use rustoon_provider_manager::{Health, SearchFailure, SearchOutcome};
pub use rustoon_reader::{Side, Step, adjacent_chapter, prefetch_window, step};
pub use shelf::{
    DiscoverFilter, Discovery, DownloadItem, HomeFeed, RefreshFailure, RefreshReport, ShelfItem,
    SortOrder, UpdateItem,
};

/// Upper bound for cached page images.
const CACHE_QUOTA_BYTES: u64 = 256 * 1024 * 1024;
/// Deadline for one provider operation.
const PROVIDER_TIMEOUT: Duration = Duration::from_secs(30);

/// A provider as shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderInfo {
    pub id: ProviderId,
    pub name: String,
    pub version: u32,
    pub api_version: u32,
    pub kind: SourceKind,
    pub categories: Vec<ContentCategory>,
    pub languages: Vec<String>,
    pub features: Vec<Capability>,
    pub provenance_url: String,
    pub permission: String,
    pub permission_url: String,
    pub attribution: String,
    pub enabled: bool,
    /// False when the provider was built for another provider API and was not
    /// loaded.
    pub compatible: bool,
    pub health: Health,
}

fn info(manifest: &ProviderManifest) -> ProviderInfo {
    ProviderInfo {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version,
        api_version: manifest.api_version,
        kind: manifest.kind,
        categories: manifest.categories.clone(),
        languages: manifest.languages.clone(),
        features: manifest.capabilities.clone(),
        provenance_url: manifest.provenance_url.clone(),
        permission: manifest.permission.clone(),
        permission_url: manifest.permission_url.clone(),
        attribution: manifest.attribution.clone(),
        enabled: false,
        compatible: manifest.compatible(),
        health: Health::Unknown,
    }
}

/// A title in the reading history with the place to resume.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryItem {
    pub content: Content,
    pub chapter_title: String,
    pub progress: ReadingProgress,
}

pub struct Rustoon {
    db: Arc<Database>,
    offline_dir: PathBuf,
    cache: FileCache<Database>,
    providers: ProviderManager,
    /// Providers that were not loaded, listed so the user can see why.
    incompatible: Vec<ProviderInfo>,
    pub library: LibraryService<Database>,
    pub reader: ReaderService<Database>,
    pub settings: SettingsService<Database>,
    pub backup: BackupService<Database>,
}

fn asset_key(provider: &ProviderId, source: &PageSource) -> String {
    match source {
        PageSource::Generated { seed } => cache_key(&[provider.as_str(), "generated", seed]),
        PageSource::Https { url } => cache_key(&[provider.as_str(), "https", url]),
    }
}

/// The providers compiled into the app.
fn built_in_providers() -> Result<Vec<Arc<dyn Provider>>> {
    Ok(vec![
        Arc::new(rustoon_provider_demo::DemoProvider::new()),
        Arc::new(rustoon_provider_peppercarrot::PepperCarrot::new()?),
        Arc::new(rustoon_provider_commons::Commons::new()?),
    ])
}

impl Rustoon {
    /// Opens (or creates) the database inside `data_dir`. Page images go to
    /// `cache_dir`. Both folders must be private to the app.
    pub fn open(data_dir: &Path, cache_dir: &Path) -> Result<Self> {
        Self::open_with(data_dir, cache_dir, built_in_providers()?)
    }

    /// Like [`Self::open`] with a chosen set of providers.
    pub fn open_with(
        data_dir: &Path,
        cache_dir: &Path,
        providers: Vec<Arc<dyn Provider>>,
    ) -> Result<Self> {
        std::fs::create_dir_all(data_dir)
            .map_err(|e| CoreError::Storage(format!("cannot create the data folder: {e}")))?;
        let db = Arc::new(Database::open(&data_dir.join("rustoon.db"))?);
        let mut manager = ProviderManager::new(PROVIDER_TIMEOUT);
        let mut incompatible = Vec::new();
        for provider in providers {
            let manifest = provider.manifest();
            if manifest.compatible() {
                manager.register(provider)?;
            } else {
                let mut rejected = info(manifest);
                rejected.health = Health::Failing(CoreError::ProviderUnavailable(format!(
                    "needs provider API {}, this app has {PROVIDER_API_VERSION}",
                    manifest.api_version
                )));
                incompatible.push(rejected);
            }
        }
        let app = Self {
            offline_dir: data_dir.join("offline"),
            cache: FileCache::open(&cache_dir.join("pages"), CACHE_QUOTA_BYTES, db.clone())?,
            providers: manager,
            incompatible,
            library: LibraryService::new(db.clone()),
            reader: ReaderService::new(db.clone()),
            settings: SettingsService::new(db.clone()),
            backup: BackupService::new(db.clone()),
            db,
        };
        app.seed_demo_catalog()?;
        app.apply_provider_updates()?;
        Ok(app)
    }

    /// The samples work offline, so they are stored right away.
    fn seed_demo_catalog(&self) -> Result<()> {
        for content in rustoon_provider_demo::catalog() {
            self.db.upsert_content(&content)?;
            self.db
                .replace_chapters(&content.key, &rustoon_provider_demo::chapters(&content.key))?;
        }
        Ok(())
    }

    /// A new version of a provider may address pages differently, so what the
    /// old one listed is fetched again. Downloads stay readable.
    fn apply_provider_updates(&self) -> Result<()> {
        for manifest in self.providers.manifests() {
            let previous = self
                .db
                .record_provider_version(&manifest.id, manifest.version)?;
            if previous.is_some_and(|v| v != manifest.version) {
                self.db.forget_page_lists(&manifest.id)?;
            }
        }
        Ok(())
    }

    /// Recently read titles, newest first.
    pub fn history(&self, limit: u32) -> Result<Vec<HistoryItem>> {
        let mut items = Vec::new();
        for progress in self.reader.history(limit)? {
            let Some(content) = self.db.content(&progress.content)? else {
                continue;
            };
            let chapter_title = self
                .db
                .chapters(&progress.content)?
                .into_iter()
                .find(|c| c.id == progress.chapter_id)
                .map_or_else(|| progress.chapter_id.as_str().to_owned(), |c| c.title);
            items.push(HistoryItem {
                content,
                chapter_title,
                progress,
            });
        }
        Ok(items)
    }

    fn provider_info(&self, manifest: &ProviderManifest) -> Result<ProviderInfo> {
        Ok(ProviderInfo {
            enabled: self.db.provider_enabled(&manifest.id)?,
            health: self.providers.health(&manifest.id),
            ..info(manifest)
        })
    }

    /// Every provider in the app, including any that could not be loaded.
    pub fn providers(&self) -> Result<Vec<ProviderInfo>> {
        let mut all = self
            .providers
            .manifests()
            .map(|m| self.provider_info(m))
            .collect::<Result<Vec<_>>>()?;
        all.extend(self.incompatible.iter().cloned());
        Ok(all)
    }

    /// Contacts one source now. A source that is off is not contacted.
    pub async fn check_provider(&self, id: &ProviderId) -> Result<ProviderInfo> {
        let provider = self.providers.get(id).ok_or(CoreError::NotFound)?;
        if !self.db.provider_enabled(id)? {
            return Err(CoreError::NotPermitted("the source is turned off".into()));
        }
        self.providers.check_health(id).await?;
        self.provider_info(provider.manifest())
    }

    pub fn set_provider_enabled(&self, id: &ProviderId, enabled: bool) -> Result<()> {
        if self.providers.get(id).is_none() {
            return Err(CoreError::NotFound);
        }
        self.db.set_provider_enabled(id, enabled)
    }

    fn enabled(&self, id: &ProviderId) -> Result<bool> {
        Ok(self.providers.get(id).is_some() && self.db.provider_enabled(id)?)
    }

    /// Searches enabled providers, or only `provider` when given. Providers that
    /// fail are listed beside the results of those that answered.
    pub async fn search(
        &self,
        provider: Option<&ProviderId>,
        query: &str,
        language: Option<&str>,
    ) -> Result<SearchOutcome> {
        let mut ids = Vec::new();
        for manifest in self.providers.manifests() {
            if provider.is_none_or(|p| p == &manifest.id)
                && self.db.provider_enabled(&manifest.id)?
            {
                ids.push(manifest.id.clone());
            }
        }
        let outcome = self.providers.search(&ids, query, language).await;
        for content in &outcome.results {
            self.db.upsert_content(content)?;
        }
        Ok(outcome)
    }

    /// Stored details, without contacting anyone.
    pub fn content(&self, key: &ContentKey) -> Result<Content> {
        self.db.content(key)?.ok_or(CoreError::NotFound)
    }

    /// Stored chapter list, without contacting anyone.
    pub fn stored_chapters(&self, key: &ContentKey) -> Result<Vec<Chapter>> {
        self.db.chapters(key)
    }

    /// Current details from the provider, or the stored copy when it is
    /// unreachable or disabled.
    pub async fn details(&self, key: &ContentKey) -> Result<Content> {
        if self.enabled(&key.provider_id)? {
            match self
                .providers
                .details(&key.provider_id, &key.content_id)
                .await
            {
                Ok(content) => {
                    self.db.upsert_content(&content)?;
                    return Ok(content);
                }
                Err(error) => return self.db.content(key)?.ok_or(error),
            }
        }
        self.content(key)
    }

    pub async fn chapters(&self, key: &ContentKey) -> Result<Vec<Chapter>> {
        if self.enabled(&key.provider_id)? {
            match self
                .providers
                .chapters(&key.provider_id, &key.content_id)
                .await
            {
                Ok(chapters) => {
                    if self.db.content(key)?.is_none() {
                        self.details(key).await?;
                    }
                    self.db.replace_chapters(key, &chapters)?;
                }
                Err(error) => {
                    let stored = self.db.chapters(key)?;
                    return if stored.is_empty() {
                        Err(error)
                    } else {
                        Ok(stored)
                    };
                }
            }
        }
        self.db.chapters(key)
    }

    /// Ordered page references of one chapter. No image is loaded. A list that
    /// was seen before is reused, so reading can continue offline.
    pub async fn pages(&self, key: &ContentKey, chapter: &SourceId) -> Result<Vec<PageRef>> {
        if let Some(pages) = self.db.page_list(key, chapter)? {
            return Ok(pages);
        }
        if !self.enabled(&key.provider_id)? {
            return Err(CoreError::ProviderUnavailable(
                "the provider is disabled".into(),
            ));
        }
        let pages = self
            .providers
            .pages(&key.provider_id, &key.content_id, chapter)
            .await?;
        let pages = rustoon_reader::ordered_pages(pages)?;
        if self.db.content(key)?.is_none() {
            self.details(key).await?;
        }
        self.db.save_page_list(key, chapter, &pages)?;
        Ok(pages)
    }

    async fn page_source(
        &self,
        key: &ContentKey,
        chapter: &SourceId,
        index: u32,
    ) -> Result<PageSource> {
        let pages = self.pages(key, chapter).await?;
        let page = pages.get(index as usize).ok_or(CoreError::NotFound)?;
        Ok(page.source.clone())
    }

    /// The image of one page as a file, produced on first use.
    pub async fn page_file(
        &self,
        key: &ContentKey,
        chapter: &SourceId,
        index: u32,
    ) -> Result<PathBuf> {
        let source = self.page_source(key, chapter, index).await?;
        let saved = self.offline_path(key, &source);
        if offline::present(&saved) {
            return Ok(saved);
        }
        self.asset_file(&key.provider_id, &source).await
    }

    pub async fn cover_file(&self, key: &ContentKey) -> Result<Option<PathBuf>> {
        match self.content(key)?.cover {
            Some(source) => Ok(Some(self.asset_file(&key.provider_id, &source).await?)),
            None => Ok(None),
        }
    }

    /// Drops a cached page that could not be decoded, so it is produced again.
    pub async fn discard_page_file(
        &self,
        key: &ContentKey,
        chapter: &SourceId,
        index: u32,
    ) -> Result<()> {
        let source = self.page_source(key, chapter, index).await?;
        let _ = std::fs::remove_file(self.offline_path(key, &source));
        self.cache.remove(&asset_key(&key.provider_id, &source))
    }

    pub fn cache_size_bytes(&self) -> Result<u64> {
        self.cache.size_bytes()
    }

    pub fn clear_cache(&self) -> Result<()> {
        self.cache.clear()
    }

    async fn asset_file(&self, provider_id: &ProviderId, source: &PageSource) -> Result<PathBuf> {
        let key = asset_key(provider_id, source);
        if let Some(path) = self.cache.get(&key)? {
            return Ok(path);
        }
        let provider = self
            .providers
            .get(provider_id)
            .ok_or_else(|| CoreError::ProviderUnavailable("provider is not installed".into()))?;
        match source {
            PageSource::Generated { seed } => self.cache.put_bytes(&key, &provider.render(seed)?),
            PageSource::Https { url } => {
                if !self.enabled(provider_id)? {
                    return Err(CoreError::ProviderUnavailable(
                        "the provider is disabled".into(),
                    ));
                }
                let temp = self.cache.temp_path();
                provider.download(url, temp.clone()).await?;
                self.cache.commit(&key, &temp)
            }
        }
    }
}

#[cfg(test)]
mod tests;
