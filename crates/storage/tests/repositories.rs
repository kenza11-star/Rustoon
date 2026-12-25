use rustoon_application::{
    BookmarkStore, ContentStore, LibraryStore, ProgressStore, SettingsStore,
};
use rustoon_domain::{
    Bookmark, Chapter, Content, ContentKey, License, ReaderSettings, ReadingDirection,
    ReadingProgress, SourceId,
};
use rustoon_storage::Database;

fn content(id: &str) -> Content {
    Content {
        meta: Default::default(),
        key: ContentKey::new("demo", id).unwrap(),
        title: format!("Title {id}"),
        authors: vec![],
        description: None,
        cover: None,
        language: Some("en".into()),
        license: License {
            name: "CC0-1.0".into(),
            url: None,
            attribution: None,
            allows_offline: true,
        },
    }
}

fn progress(id: &str, chapter: &str, page: u32, at: i64) -> ReadingProgress {
    ReadingProgress {
        content: content(id).key,
        chapter_id: SourceId::new(chapter).unwrap(),
        page_index: page,
        page_count: 10,
        page_offset: 0.25,
        updated_at_unix_ms: at,
    }
}

#[test]
fn data_survives_reopening_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.db");
    let settings = ReaderSettings {
        direction: ReadingDirection::RightToLeft,
        ..Default::default()
    };
    {
        let db = Database::open(&path).unwrap();
        db.upsert_content(&content("a")).unwrap();
        db.add_to_library(&content("a").key, 5).unwrap();
        db.save_progress(&progress("a", "1", 3, 10)).unwrap();
        db.save_reader_settings(&settings).unwrap();
    }
    let db = Database::open(&path).unwrap();
    assert_eq!(db.library().unwrap()[0].content, content("a"));
    assert_eq!(
        db.latest_progress(&content("a").key).unwrap(),
        Some(progress("a", "1", 3, 10))
    );
    assert_eq!(db.reader_settings().unwrap(), settings);
}

#[test]
fn library_add_is_idempotent_and_removable() {
    let db = Database::open_in_memory().unwrap();
    let key = content("a").key;
    db.upsert_content(&content("a")).unwrap();
    db.add_to_library(&key, 1).unwrap();
    db.add_to_library(&key, 2).unwrap();
    assert_eq!(db.library().unwrap().len(), 1);
    assert_eq!(db.library().unwrap()[0].added_at_unix_ms, 1);
    db.remove_from_library(&key).unwrap();
    assert!(!db.in_library(&key).unwrap());
    assert!(db.content(&key).unwrap().is_some(), "details are kept");
}

#[test]
fn library_requires_stored_content() {
    let db = Database::open_in_memory().unwrap();
    assert!(db.add_to_library(&content("ghost").key, 1).is_err());
}

#[test]
fn older_progress_never_overwrites_newer() {
    let db = Database::open_in_memory().unwrap();
    db.upsert_content(&content("a")).unwrap();
    db.save_progress(&progress("a", "1", 5, 100)).unwrap();
    db.save_progress(&progress("a", "1", 1, 50)).unwrap();
    let stored = db
        .progress(&content("a").key, &SourceId::new("1").unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(stored.page_index, 5);
}

#[test]
fn history_lists_each_title_once_newest_first() {
    let db = Database::open_in_memory().unwrap();
    db.upsert_content(&content("a")).unwrap();
    db.upsert_content(&content("b")).unwrap();
    db.save_progress(&progress("a", "1", 1, 10)).unwrap();
    db.save_progress(&progress("b", "1", 1, 20)).unwrap();
    db.save_progress(&progress("a", "2", 2, 30)).unwrap();
    let history = db.recent_progress(10).unwrap();
    let seen: Vec<_> = history
        .iter()
        .map(|p| (p.content.content_id.as_str(), p.chapter_id.as_str()))
        .collect();
    assert_eq!(seen, [("a", "2"), ("b", "1")]);
    db.clear_history(&content("a").key).unwrap();
    assert_eq!(db.recent_progress(10).unwrap().len(), 1);
}

#[test]
fn chapters_are_ordered_and_replaced_atomically() {
    let db = Database::open_in_memory().unwrap();
    let key = content("a").key;
    db.upsert_content(&content("a")).unwrap();
    let chapter = |id: &str, order| Chapter {
        content: key.clone(),
        id: SourceId::new(id).unwrap(),
        order,
        title: id.into(),
        language: None,
    };
    db.replace_chapters(&key, &[chapter("two", 2), chapter("one", 1)])
        .unwrap();
    let foreign = Chapter {
        content: content("b").key,
        ..chapter("x", 1)
    };
    assert!(db.replace_chapters(&key, &[foreign]).is_err());
    let ids: Vec<_> = db
        .chapters(&key)
        .unwrap()
        .into_iter()
        .map(|c| String::from(c.id))
        .collect();
    assert_eq!(ids, ["one", "two"]);
}

#[test]
fn bookmarks_round_trip() {
    let db = Database::open_in_memory().unwrap();
    db.upsert_content(&content("a")).unwrap();
    let bookmark = Bookmark {
        content: content("a").key,
        chapter_id: SourceId::new("1").unwrap(),
        page_index: 2,
        created_at_unix_ms: 7,
    };
    db.add_bookmark(&bookmark).unwrap();
    assert_eq!(
        db.bookmarks(&bookmark.content).unwrap(),
        std::slice::from_ref(&bookmark)
    );
    db.remove_bookmark(&bookmark.content, &bookmark.chapter_id, 2)
        .unwrap();
    assert!(db.bookmarks(&bookmark.content).unwrap().is_empty());
}
