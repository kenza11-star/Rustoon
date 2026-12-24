//! The browser store must behave like the SQLite store the native apps use.

use rustoon_application::{
    BookmarkStore, ContentStore, LibraryStore, ProgressStore, SettingsStore,
};
use rustoon_domain::{
    Bookmark, ContentKey, ReaderSettings, ReadingMode, ReadingProgress, SourceId,
};
use rustoon_provider_demo as demo;
use rustoon_storage::Database;
use rustoon_web::MemoryStore;

/// Runs one scenario and returns everything observable as text.
fn observe<S>(store: &S) -> Vec<String>
where
    S: ContentStore + LibraryStore + ProgressStore + SettingsStore + BookmarkStore,
{
    let mut seen = Vec::new();
    let catalog = demo::catalog();
    for content in &catalog {
        store.upsert_content(content).unwrap();
        let mut chapters = demo::chapters(&content.key);
        chapters.reverse();
        store.replace_chapters(&content.key, &chapters).unwrap();
    }
    let keys: Vec<ContentKey> = catalog.iter().map(|c| c.key.clone()).collect();
    seen.push(format!("{:?}", store.chapters(&keys[0]).unwrap()));

    store.add_to_library(&keys[0], 10).unwrap();
    store.add_to_library(&keys[1], 20).unwrap();
    store.add_to_library(&keys[2], 20).unwrap();
    store.add_to_library(&keys[0], 99).unwrap();
    seen.push(format!("{:?}", store.library().unwrap()));
    store.remove_from_library(&keys[1]).unwrap();
    seen.push(format!("{}", store.in_library(&keys[1]).unwrap()));

    let save = |key: &ContentKey, chapter: &str, page: u32, at: i64| {
        store
            .save_progress(&ReadingProgress {
                content: key.clone(),
                chapter_id: SourceId::new(chapter).unwrap(),
                page_index: page,
                page_count: 8,
                page_offset: 0.5,
                updated_at_unix_ms: at,
            })
            .unwrap();
    };
    save(&keys[0], "ch1", 1, 100);
    save(&keys[0], "ch2", 2, 300);
    save(&keys[1], "ch1", 3, 200);
    save(&keys[0], "ch2", 7, 250); // older than what is stored: ignored
    save(&keys[2], "ch1", 4, 300); // same moment as keys[0]
    save(&keys[0], "ch1", 5, 300); // ties with ch2 inside one title
    seen.push(format!(
        "{:?}",
        store
            .progress(&keys[0], &SourceId::new("ch2").unwrap())
            .unwrap()
    ));
    seen.push(format!("{:?}", store.latest_progress(&keys[0]).unwrap()));
    let mut recent = store.recent_progress(10).unwrap();
    // The order of two titles read in the same millisecond is unspecified.
    recent.sort_by_key(|p| (-p.updated_at_unix_ms, p.content.clone()));
    seen.push(format!("{recent:?}"));
    seen.push(format!("{:?}", store.all_progress().unwrap()));
    store.clear_history(&keys[0]).unwrap();
    seen.push(format!("{:?}", store.latest_progress(&keys[0]).unwrap()));

    for (chapter, page) in [("ch2", 1), ("ch1", 5), ("ch1", 2), ("ch1", 5)] {
        store
            .add_bookmark(&Bookmark {
                content: keys[0].clone(),
                chapter_id: SourceId::new(chapter).unwrap(),
                page_index: page,
                created_at_unix_ms: 1,
            })
            .unwrap();
    }
    store
        .remove_bookmark(&keys[0], &SourceId::new("ch1").unwrap(), 2)
        .unwrap();
    seen.push(format!("{:?}", store.bookmarks(&keys[0]).unwrap()));
    seen.push(format!("{:?}", store.all_bookmarks().unwrap()));

    let settings = ReaderSettings {
        mode: ReadingMode::Horizontal,
        ..Default::default()
    };
    store.save_reader_settings(&settings).unwrap();
    seen.push(format!("{:?}", store.reader_settings().unwrap()));
    seen
}

#[test]
fn memory_store_matches_sqlite() {
    let folder = std::env::temp_dir().join(format!("rustoon-parity-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let sqlite = Database::open(&folder.join("parity.db")).unwrap();
    let expected = observe(&sqlite);
    drop(sqlite);
    std::fs::remove_dir_all(&folder).ok();
    let actual = observe(&MemoryStore::default());
    for (index, (actual, expected)) in actual.iter().zip(&expected).enumerate() {
        assert_eq!(actual, expected, "observation {index}");
    }
    assert_eq!(actual.len(), expected.len());
}
