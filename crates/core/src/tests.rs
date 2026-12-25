use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use async_trait::async_trait;
use rustoon_provider_api::{Capability, ProviderManifest};

use super::*;

fn open(dir: &Path) -> Rustoon {
    Rustoon::open(dir, dir).unwrap()
}

async fn first_sample(app: &Rustoon) -> (ContentKey, SourceId) {
    let demo = ProviderId::new("demo").unwrap();
    let key = app
        .search(Some(&demo), "lighthouse", None)
        .await
        .unwrap()
        .results[0]
        .key
        .clone();
    let chapter = app.chapters(&key).await.unwrap()[0].id.clone();
    (key, chapter)
}

#[tokio::test]
async fn library_and_progress_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let key = {
        let app = open(dir.path());
        let (key, chapter) = first_sample(&app).await;
        app.library.add(&key).unwrap();
        app.reader
            .save_progress(key.clone(), chapter, 4, 8, 0.5)
            .unwrap();
        key
    };
    let app = open(dir.path());
    assert_eq!(app.library.entries().unwrap()[0].content.key, key);
    let progress = app.reader.latest_progress(&key).unwrap().unwrap();
    assert_eq!((progress.page_index, progress.page_count), (4, 8));
}

#[tokio::test]
async fn unknown_titles_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let app = open(dir.path());
    let ghost = ContentKey::new("demo", "ghost").unwrap();
    assert_eq!(app.details(&ghost).await, Err(CoreError::NotFound));
    assert_eq!(app.library.add(&ghost), Err(CoreError::NotFound));
}

#[tokio::test]
async fn a_chapter_is_read_one_page_file_at_a_time() {
    let dir = tempfile::tempdir().unwrap();
    let app = open(dir.path());
    let (key, chapter) = first_sample(&app).await;
    assert_eq!(app.cache_size_bytes().unwrap(), 0, "listing loads nothing");
    assert_eq!(app.pages(&key, &chapter).await.unwrap().len(), 8);
    let first = app.page_file(&key, &chapter, 0).await.unwrap();
    let cached = app.cache_size_bytes().unwrap();
    assert_eq!(cached, std::fs::metadata(&first).unwrap().len());

    std::fs::write(&first, b"broken").unwrap();
    let again = app.page_file(&key, &chapter, 0).await.unwrap();
    assert_eq!(std::fs::metadata(again).unwrap().len(), cached);
    assert_eq!(
        app.page_file(&key, &chapter, 8).await,
        Err(CoreError::NotFound)
    );
}

/// An online provider that can be switched off like a lost connection.
struct Flaky {
    manifest: ProviderManifest,
    online: AtomicBool,
    chapter_count: AtomicU32,
}

impl Flaky {
    fn new() -> Self {
        Self {
            manifest: ProviderManifest {
                id: ProviderId::new("flaky").unwrap(),
                name: "Flaky".into(),
                version: 1,
                api_version: PROVIDER_API_VERSION,
                kind: SourceKind::Authorized,
                categories: vec![ContentCategory::Sample],
                provenance_url: "https://flaky.test/api".into(),
                languages: vec!["en".into()],
                capabilities: vec![
                    Capability::Search,
                    Capability::Details,
                    Capability::Chapters,
                    Capability::Pages,
                ],
                allowed_hosts: vec!["flaky.test".into()],
                permission: "test".into(),
                permission_url: "https://flaky.test/license".into(),
                attribution: "test".into(),
            },
            online: AtomicBool::new(true),
            chapter_count: AtomicU32::new(1),
        }
    }

    fn check(&self) -> Result<()> {
        if self.online.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err(CoreError::Network("offline".into()))
        }
    }

    fn content() -> Content {
        Content {
            meta: Default::default(),
            key: ContentKey::new("flaky", "t").unwrap(),
            title: "Flaky title".into(),
            authors: vec![],
            description: None,
            cover: None,
            language: Some("en".into()),
            license: License {
                name: "CC0".into(),
                url: None,
                attribution: None,
                allows_offline: true,
            },
        }
    }
}

#[async_trait]
impl Provider for Flaky {
    fn manifest(&self) -> &ProviderManifest {
        &self.manifest
    }
    async fn health_check(&self) -> Result<()> {
        self.check()
    }
    async fn search(&self, _: &str, _: Option<&str>) -> Result<Vec<Content>> {
        self.check()?;
        Ok(vec![Self::content()])
    }
    async fn details(&self, _: &SourceId) -> Result<Content> {
        self.check()?;
        Ok(Self::content())
    }
    async fn chapters(&self, _: &SourceId) -> Result<Vec<Chapter>> {
        self.check()?;
        (1..=self.chapter_count.load(Ordering::SeqCst))
            .map(|n| {
                Ok(Chapter {
                    content: Self::content().key,
                    id: SourceId::new(n.to_string())?,
                    order: n,
                    title: format!("Chapter {n}"),
                    language: None,
                })
            })
            .collect()
    }
    async fn pages(&self, _: &SourceId, _: &SourceId) -> Result<Vec<PageRef>> {
        self.check()?;
        Ok(vec![PageRef {
            index: 0,
            source: PageSource::Https {
                url: "https://flaky.test/0.png".into(),
            },
        }])
    }
    async fn download(&self, _: &str, target: PathBuf) -> Result<()> {
        self.check()?;
        std::fs::write(target, b"image").map_err(|e| CoreError::Storage(e.to_string()))
    }
}

#[tokio::test]
async fn an_outage_or_disabled_provider_keeps_stored_data_readable() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(Flaky::new());
    let app = Rustoon::open_with(
        dir.path(),
        dir.path(),
        vec![
            Arc::new(rustoon_provider_demo::DemoProvider::new()),
            flaky.clone(),
        ],
    )
    .unwrap();
    let key = Flaky::content().key;
    let chapter = SourceId::new("1").unwrap();
    assert_eq!(app.search(None, "", None).await.unwrap().results.len(), 4);
    app.library.add(&key).unwrap();
    app.chapters(&key).await.unwrap();
    app.page_file(&key, &chapter, 0).await.unwrap();

    flaky.online.store(false, Ordering::SeqCst);
    let outcome = app.search(None, "", None).await.unwrap();
    assert_eq!(outcome.results.len(), 3, "the samples still answer");
    assert_eq!(outcome.failures.len(), 1);
    assert_eq!(app.details(&key).await.unwrap().title, "Flaky title");
    assert_eq!(app.chapters(&key).await.unwrap().len(), 1);
    assert!(app.page_file(&key, &chapter, 0).await.is_ok());

    app.set_provider_enabled(&key.provider_id, false).unwrap();
    assert!(
        app.search(None, "", None)
            .await
            .unwrap()
            .failures
            .is_empty()
    );
    assert_eq!(app.library.entries().unwrap().len(), 1);
    assert!(app.page_file(&key, &chapter, 0).await.is_ok());
    app.clear_cache().unwrap();
    assert!(matches!(
        app.page_file(&key, &chapter, 0).await,
        Err(CoreError::ProviderUnavailable(_))
    ));
}

#[tokio::test]
async fn downloaded_chapters_outlive_the_cache_and_the_provider() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(Flaky::new());
    let app = Rustoon::open_with(dir.path(), dir.path(), vec![flaky.clone()]).unwrap();
    let key = Flaky::content().key;
    let chapter = SourceId::new("1").unwrap();
    app.search(None, "", None).await.unwrap();
    app.chapters(&key).await.unwrap();

    let job = app.download_chapter(&key, &chapter).await.unwrap();
    assert!(job.is_complete() && job.total == 1);
    app.clear_cache().unwrap();
    flaky.online.store(false, Ordering::SeqCst);
    let file = app.page_file(&key, &chapter, 0).await.unwrap();
    assert_eq!(std::fs::read(file).unwrap(), b"image");

    app.remove_download(&key, &chapter).await.unwrap();
    assert_eq!(app.download_status(&key, &chapter).unwrap(), None);
    assert!(app.page_file(&key, &chapter, 0).await.is_err());
}

#[tokio::test]
async fn history_names_the_chapter_to_resume() {
    let dir = tempfile::tempdir().unwrap();
    let app = open(dir.path());
    let (key, chapter) = first_sample(&app).await;
    app.reader
        .save_progress(key.clone(), chapter, 2, 8, 0.0)
        .unwrap();
    let history = app.history(10).unwrap();
    assert_eq!(history[0].content.key, key);
    assert_eq!(history[0].chapter_title, "Chapter 1");
}

#[tokio::test]
async fn a_backup_restores_into_an_empty_install_and_only_merges() {
    let old = tempfile::tempdir().unwrap();
    let app = open(old.path());
    let (key, chapter) = first_sample(&app).await;
    app.library.add(&key).unwrap();
    app.reader
        .save_progress(key.clone(), chapter.clone(), 2, 8, 0.5)
        .unwrap();
    app.reader.toggle_bookmark(&key, &chapter, 2).unwrap();
    let backup = app.backup.export().unwrap();

    let new = tempfile::tempdir().unwrap();
    let restored = open(new.path());
    let summary = restored.backup.restore(&backup).unwrap();
    assert_eq!(
        (summary.titles, summary.progress, summary.bookmarks),
        (1, 1, 1)
    );
    let saved = restored.reader.progress(&key, &chapter).unwrap().unwrap();
    assert_eq!((saved.page_index, saved.page_offset), (2, 0.5));

    // Newer local reading wins, and restoring again changes nothing.
    std::thread::sleep(std::time::Duration::from_millis(5));
    restored
        .reader
        .save_progress(key.clone(), chapter.clone(), 6, 8, 0.0)
        .unwrap();
    restored.backup.restore(&backup).unwrap();
    assert_eq!(
        restored
            .reader
            .progress(&key, &chapter)
            .unwrap()
            .unwrap()
            .page_index,
        6
    );
    assert_eq!(restored.library.entries().unwrap().len(), 1);
    assert_eq!(restored.reader.bookmarks(&key).unwrap().len(), 1);
}

#[tokio::test]
async fn a_bad_backup_writes_nothing_and_cannot_grant_permissions() {
    let dir = tempfile::tempdir().unwrap();
    let app = open(dir.path());
    let (key, chapter) = first_sample(&app).await;
    app.library.add(&key).unwrap();
    app.reader
        .save_progress(key.clone(), chapter.clone(), 2, 8, 0.0)
        .unwrap();
    let backup = app.backup.export().unwrap();

    let target = tempfile::tempdir().unwrap();
    let other = open(target.path());
    for bad in [
        "{".to_owned(),
        backup.replace("rustoon-backup", "something-else"),
        backup.replace("\"version\":1", "\"version\":9"),
        backup.replace("\"page_index\":2", "\"page_index\":200"),
    ] {
        assert!(other.backup.restore(&bad).is_err());
    }
    assert!(other.library.entries().unwrap().is_empty());

    // A title this install does not know arrives without download permission.
    let foreign = backup.replace(key.content_id.as_str(), "unknown-title");
    other.backup.restore(&foreign).unwrap();
    let added = other.library.entries().unwrap().remove(0).content;
    assert!(!added.license.allows_offline);
}

#[tokio::test]
async fn a_provider_update_refetches_page_lists_but_keeps_downloads() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache");
    let at_version = |version| {
        let mut provider = Flaky::new();
        provider.manifest.version = version;
        let provider = Arc::new(provider);
        let app =
            Rustoon::open_with(&dir.path().join("data"), &cache, vec![provider.clone()]).unwrap();
        (app, provider)
    };
    let key = Flaky::content().key;
    let read = SourceId::new("ch1").unwrap();
    let kept = SourceId::new("ch2").unwrap();

    let (app, _) = at_version(1);
    app.details(&key).await.unwrap();
    app.pages(&key, &read).await.unwrap();
    app.download_chapter(&key, &kept).await.unwrap();
    drop(app);

    // Same version: the stored list answers even with the source down.
    let (app, provider) = at_version(1);
    provider.online.store(false, Ordering::SeqCst);
    assert!(app.pages(&key, &read).await.is_ok());
    drop(app);

    let (app, provider) = at_version(2);
    provider.online.store(false, Ordering::SeqCst);
    assert!(app.pages(&key, &read).await.is_err(), "stale list was kept");
    assert!(app.pages(&key, &kept).await.is_ok(), "download was lost");
    drop(app);

    // A provider that is gone leaves the library and downloads readable.
    let app = Rustoon::open_with(&dir.path().join("data"), &cache, Vec::new()).unwrap();
    assert_eq!(app.content(&key).unwrap().key, key);
    assert!(app.pages(&key, &kept).await.is_ok());
}

#[tokio::test]
async fn source_health_and_compatibility_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(Flaky::new());
    let mut old = Flaky::new();
    old.manifest.id = ProviderId::new("too-new").unwrap();
    old.manifest.api_version = PROVIDER_API_VERSION + 1;
    let app =
        Rustoon::open_with(dir.path(), dir.path(), vec![flaky.clone(), Arc::new(old)]).unwrap();

    let list = app.providers().unwrap();
    assert_eq!(list.len(), 2);
    assert!(list[0].compatible && list[0].health == Health::Unknown);
    assert!(!list[1].compatible && !list[1].enabled);
    assert!(matches!(list[1].health, Health::Failing(_)));

    let id = list[0].id.clone();
    assert_eq!(
        app.check_provider(&id).await.unwrap().health,
        Health::Healthy
    );
    flaky.online.store(false, Ordering::SeqCst);
    let health = app.check_provider(&id).await.unwrap().health;
    assert!(matches!(health, Health::Failing(_)));

    app.set_provider_enabled(&id, false).unwrap();
    assert!(matches!(
        app.check_provider(&id).await,
        Err(CoreError::NotPermitted(_))
    ));
}

/// Every built-in source must say where its content comes from, why it may be
/// shown, what it can do and how that was tested.
#[test]
fn every_built_in_source_is_documented() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/providers");
    for provider in built_in_providers().unwrap() {
        let manifest = provider.manifest();
        manifest.validate().unwrap();
        let path = docs.join(format!("{}.md", manifest.id.as_str()));
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
        for section in ["Provenance", "Permission", "Features", "Test evidence"] {
            assert!(
                text.contains(&format!("## {section}")),
                "{} lacks {section}",
                path.display()
            );
        }
        assert!(
            text.contains(&manifest.permission_url),
            "{}",
            path.display()
        );
    }
    let linked = std::fs::read_to_string(docs.join("linked-sources.md")).unwrap();
    for source in linked_sources() {
        assert!(
            linked.contains(source.url),
            "{} is undocumented",
            source.name
        );
    }
}

#[test]
fn linked_sources_are_links_only() {
    let loaded: Vec<_> = built_in_providers()
        .unwrap()
        .iter()
        .map(|p| p.manifest().clone())
        .collect();
    for source in linked_sources() {
        assert!(source.url.starts_with("https://"));
        let host = source.url.trim_start_matches("https://");
        let host = host.split('/').next().unwrap();
        assert!(
            loaded
                .iter()
                .all(|m| !m.allowed_hosts.iter().any(|h| h == host)),
            "no provider may request {host}"
        );
    }
}

fn open_flaky(dir: &Path) -> (Rustoon, Arc<Flaky>) {
    let flaky = Arc::new(Flaky::new());
    let app = Rustoon::open_with(dir, dir, vec![flaky.clone()]).unwrap();
    (app, flaky)
}

#[tokio::test]
async fn only_chapters_that_appear_later_are_updates() {
    let dir = tempfile::tempdir().unwrap();
    let (app, flaky) = open_flaky(dir.path());
    let key = app.search(None, "", None).await.unwrap().results[0]
        .key
        .clone();
    app.chapters(&key).await.unwrap();
    app.library.add(&key).unwrap();
    assert!(
        app.updates(50).unwrap().is_empty(),
        "the first list is known"
    );
    assert_eq!(app.shelf().unwrap()[0].unread_count, 1);

    flaky.chapter_count.store(3, Ordering::SeqCst);
    let report = app.refresh_library().await.unwrap();
    assert_eq!((report.checked, report.new_chapters), (1, 2));
    let updates = app.updates(50).unwrap();
    assert_eq!(updates.len(), 2);
    assert!(!updates[0].read);
    assert!(app.shelf().unwrap()[0].has_new);
    assert_eq!(app.refresh_library().await.unwrap().new_chapters, 0);

    flaky.online.store(false, Ordering::SeqCst);
    let report = app.refresh_library().await.unwrap();
    assert_eq!(report.failures.len(), 1);
    assert_eq!(app.shelf().unwrap()[0].chapter_count, 3);
}

#[tokio::test]
async fn reading_state_is_kept_backed_up_and_migrated() {
    let dir = tempfile::tempdir().unwrap();
    let app = open(dir.path());
    let (key, chapter) = first_sample(&app).await;
    app.reader
        .save_progress(key.clone(), chapter.clone(), 7, 8, 0.0)
        .unwrap();
    assert_eq!(app.read_chapters(&key).unwrap(), vec![chapter.clone()]);
    app.set_title_categories(&key, &[" Favourites ".into()])
        .unwrap();
    app.set_reading_status(&key, ReadingStatus::OnHold).unwrap();
    assert_eq!(app.title_categories(&key).unwrap(), vec!["Favourites"]);
    assert!(app.create_category("  ").is_err());

    let backup = app.backup.export().unwrap();
    let other = tempfile::tempdir().unwrap();
    let restored = open(other.path());
    restored.backup.restore(&backup).unwrap();
    assert_eq!(
        restored.reading_status(&key).unwrap(),
        ReadingStatus::OnHold
    );
    assert_eq!(restored.title_categories(&key).unwrap(), vec!["Favourites"]);
    assert_eq!(restored.read_chapters(&key).unwrap(), vec![chapter]);

    let demo = ProviderId::new("demo").unwrap();
    let target = app
        .search(Some(&demo), "", None)
        .await
        .unwrap()
        .results
        .into_iter()
        .map(|c| c.key)
        .find(|k| *k != key)
        .unwrap();
    app.migrate(&key, &target).await.unwrap();
    let shelf = app.shelf().unwrap();
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].content.key, target);
    assert_eq!(shelf[0].status, ReadingStatus::OnHold);
    assert_eq!(app.read_chapters(&target).unwrap().len(), 1);
    assert_eq!(
        app.reader
            .latest_progress(&target)
            .unwrap()
            .unwrap()
            .page_index,
        7
    );
}

#[tokio::test]
async fn discovery_filters_by_what_sources_report() {
    let dir = tempfile::tempdir().unwrap();
    let app = open(dir.path());
    let demo = ProviderId::new("demo").unwrap();
    let mut filter = DiscoverFilter {
        provider: Some(demo),
        sort: SortOrder::TitleDescending,
        ..DiscoverFilter::default()
    };
    let all = app.discover("", &filter).await.unwrap();
    assert_eq!(all.genres, vec!["Sample"]);
    assert!(all.results.windows(2).all(|w| w[0].title >= w[1].title));
    filter.content_type = Some(ContentType::Manhwa);
    assert!(app.discover("", &filter).await.unwrap().results.is_empty());
}
