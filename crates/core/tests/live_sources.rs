//! The whole path through the core against the real sources: catalog, details,
//! chapters and page files. Run explicitly: `cargo test -- --ignored`.

use rustoon_core::{Health, ProviderId, Rustoon};

#[tokio::test]
#[ignore = "needs the network"]
async fn every_real_source_can_be_read() {
    let dir = tempfile::tempdir().unwrap();
    let app = Rustoon::open(&dir.path().join("data"), &dir.path().join("cache")).unwrap();
    for name in ["peppercarrot", "commons"] {
        let id = ProviderId::new(name).unwrap();
        let checked = app.check_provider(&id).await.unwrap();
        assert_eq!(checked.health, Health::Healthy, "{name}");

        let catalog = app.search(Some(&id), "", Some("en")).await.unwrap();
        assert!(catalog.failures.is_empty(), "{:?}", catalog.failures);
        let key = catalog.results.first().expect("a title").key.clone();
        assert_eq!(app.details(&key).await.unwrap().key, key);
        let chapters = app.chapters(&key).await.unwrap();
        let chapter = &chapters.first().expect("a chapter").id;
        let pages = app.pages(&key, chapter).await.unwrap();
        assert!(!pages.is_empty(), "{name}");
        for page in &pages {
            let file = app.page_file(&key, chapter, page.index).await.unwrap();
            let size = std::fs::metadata(file).unwrap().len();
            assert!(size > 1_000, "{name} page {} has {size} bytes", page.index);
        }
        println!(
            "{name}: {} chapters, {} pages read",
            chapters.len(),
            pages.len()
        );
    }
}
