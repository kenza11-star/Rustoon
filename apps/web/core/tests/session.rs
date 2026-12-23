use rustoon_domain::{ReaderSettings, ReadingDirection, ReadingMode};
use rustoon_web::{Session, StepView};

#[test]
fn a_reload_keeps_the_library_history_and_position() {
    let first = Session::new(None).unwrap();
    first.set_in_library("paper-lighthouse", true).unwrap();
    assert_eq!(
        first.open_chapter("paper-lighthouse", "ch1").unwrap().page,
        0
    );
    first
        .save_progress("paper-lighthouse", "ch1", 3, 8, 0.25)
        .unwrap();
    assert!(first.toggle_bookmark("paper-lighthouse", "ch1", 3).unwrap());

    let again = Session::new(Some(&first.snapshot().unwrap())).unwrap();
    let chapter = again.open_chapter("paper-lighthouse", "ch1").unwrap();
    assert_eq!((chapter.page, chapter.offset), (3, 0.25));
    assert_eq!(chapter.bookmarked_pages, vec![3]);
    assert_eq!(again.library().unwrap().len(), 1);
    assert_eq!(again.history().unwrap()[0].chapter_title, "Chapter 1");
}

#[test]
fn damaged_or_newer_saved_data_is_refused() {
    assert!(Session::new(Some("{")).is_err());
    let snapshot = Session::new(None).unwrap().snapshot().unwrap();
    let newer = snapshot.replace("\"version\":1", "\"version\":2");
    assert!(Session::new(Some(&newer)).is_err());
}

#[test]
fn pages_are_rendered_and_bounded() {
    let session = Session::new(None).unwrap();
    let png = session.page_png("long-strip", "ch1", 11).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert!(session.page_png("long-strip", "ch1", 12).is_err());
}

#[test]
fn shared_reader_cases() {
    let cases = include_str!("../../../../tests/behavior/reader_steps.tsv");
    let session = Session::new(None).unwrap();
    for line in cases
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        session
            .save_settings(&ReaderSettings {
                mode: if f[2] == "vertical" {
                    ReadingMode::Vertical
                } else {
                    ReadingMode::Horizontal
                },
                direction: if f[3] == "rtl" {
                    ReadingDirection::RightToLeft
                } else {
                    ReadingDirection::LeftToRight
                },
                ..Default::default()
            })
            .unwrap();
        let actual = session
            .step(
                f[0].parse().unwrap(),
                f[1].parse().unwrap(),
                f[4] == "right",
            )
            .unwrap();
        let expected = match f[5] {
            "previous" => StepView::PreviousChapter,
            "next" => StepView::NextChapter,
            index => StepView::Page {
                index: index.parse().unwrap(),
            },
        };
        assert_eq!(actual, expected, "case: {line}");
    }
}
