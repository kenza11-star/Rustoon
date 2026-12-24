//! How two copies of a reader's data become one. See `docs/sync-design.md`.
//!
//! Every record carries the time of its last change, and a removal is a record
//! too (a tombstone), so it is not undone by a device that has not heard of it.
//! For each record the greater [`Stamped`] wins: later time first, then
//! "present" over "removed", then the greater value. Taking a maximum makes the
//! merge commutative, associative and idempotent, so devices may exchange data
//! in any order, any number of times.

use std::collections::BTreeMap;

use rustoon_domain::{ContentKey, SourceId};

/// A value and when it was set. `None` records a removal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamped<T> {
    // Field order is the comparison order.
    pub at_unix_ms: i64,
    pub value: Option<T>,
}

/// Where reading stopped. Compares by page first, so a tie keeps the further one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub page_index: u32,
    pub offset_permille: u16,
    pub page_count: u32,
}

pub type ChapterKey = (ContentKey, SourceId);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Replica {
    /// Value: when the title was first added.
    pub library: BTreeMap<ContentKey, Stamped<i64>>,
    pub progress: BTreeMap<ChapterKey, Stamped<Position>>,
    pub bookmarks: BTreeMap<(ChapterKey, u32), Stamped<()>>,
    /// Reader settings as one JSON document; they change together.
    pub settings: Option<Stamped<String>>,
}

fn merge_map<K: Ord + Clone, T: Ord + Clone>(
    into: &mut BTreeMap<K, Stamped<T>>,
    from: &BTreeMap<K, Stamped<T>>,
) {
    for (key, theirs) in from {
        match into.get_mut(key) {
            Some(ours) if &*ours >= theirs => {}
            Some(ours) => *ours = theirs.clone(),
            None => {
                into.insert(key.clone(), theirs.clone());
            }
        }
    }
}

impl Replica {
    pub fn merge(&mut self, other: &Self) {
        merge_map(&mut self.library, &other.library);
        merge_map(&mut self.progress, &other.progress);
        merge_map(&mut self.bookmarks, &other.bookmarks);
        // `None` is smaller than any `Some`.
        if other.settings > self.settings {
            self.settings.clone_from(&other.settings);
        }
    }

    /// A device with a fast clock would otherwise win every conflict. The
    /// receiving side calls this on incoming data before merging it.
    pub fn clamp_times(&mut self, latest_unix_ms: i64) {
        let clamp = |at: &mut i64| *at = (*at).min(latest_unix_ms);
        self.library
            .values_mut()
            .for_each(|r| clamp(&mut r.at_unix_ms));
        self.progress
            .values_mut()
            .for_each(|r| clamp(&mut r.at_unix_ms));
        self.bookmarks
            .values_mut()
            .for_each(|r| clamp(&mut r.at_unix_ms));
        if let Some(settings) = &mut self.settings {
            clamp(&mut settings.at_unix_ms);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn title(n: u8) -> ContentKey {
        ContentKey::new("demo", format!("t{n}")).unwrap()
    }

    fn chapter() -> ChapterKey {
        (title(0), SourceId::new("ch1").unwrap())
    }

    fn stamped<T>(at_unix_ms: i64, value: Option<T>) -> Stamped<T> {
        Stamped { at_unix_ms, value }
    }

    fn merged(a: &Replica, b: &Replica) -> Replica {
        let mut out = a.clone();
        out.merge(b);
        out
    }

    fn reading(page_index: u32, at: i64) -> Replica {
        let position = Position {
            page_index,
            offset_permille: 0,
            page_count: 20,
        };
        Replica {
            progress: [(chapter(), stamped(at, Some(position)))].into(),
            ..Default::default()
        }
    }

    fn library(at: i64, added: Option<i64>) -> Replica {
        Replica {
            library: [(title(0), stamped(at, added))].into(),
            ..Default::default()
        }
    }

    #[test]
    fn the_latest_reading_wins_even_on_an_earlier_page() {
        let out = merged(&reading(15, 100), &reading(3, 200));
        assert_eq!(out, reading(3, 200));
    }

    #[test]
    fn simultaneous_reading_keeps_the_further_page() {
        assert_eq!(merged(&reading(9, 100), &reading(4, 100)), reading(9, 100));
    }

    #[test]
    fn a_removal_is_not_undone_by_a_stale_device() {
        let out = merged(&library(100, Some(100)), &library(200, None));
        assert_eq!(out, library(200, None));
    }

    #[test]
    fn adding_again_after_a_removal_brings_it_back() {
        let out = merged(&library(200, None), &library(300, Some(300)));
        assert_eq!(out, library(300, Some(300)));
    }

    #[test]
    fn a_tie_between_keep_and_remove_keeps() {
        let out = merged(&library(100, None), &library(100, Some(5)));
        assert_eq!(out, library(100, Some(5)));
    }

    #[test]
    fn a_fast_clock_is_clamped() {
        let mut skewed = reading(1, 9_999_999);
        skewed.clamp_times(500);
        assert_eq!(merged(&skewed, &reading(8, 600)), reading(8, 600));
    }

    fn record<T: std::fmt::Debug + Clone>(
        value: impl Strategy<Value = T>,
    ) -> impl Strategy<Value = Stamped<T>> {
        (0i64..4, proptest::option::of(value)).prop_map(|(at, value)| stamped(at, value))
    }

    fn replica() -> impl Strategy<Value = Replica> {
        let position = (0u32..3, 0u16..3).prop_map(|(page_index, offset_permille)| Position {
            page_index,
            offset_permille,
            page_count: 3,
        });
        (
            proptest::collection::btree_map((0u8..3).prop_map(title), record(0i64..3), 0..3),
            proptest::collection::btree_map(Just(chapter()), record(position), 0..2),
            proptest::collection::btree_map(
                (0u32..3).prop_map(|p| (chapter(), p)),
                record(Just(())),
                0..3,
            ),
            proptest::option::of(record("[ab]")),
        )
            .prop_map(|(library, progress, bookmarks, settings)| Replica {
                library,
                progress,
                bookmarks,
                settings,
            })
    }

    proptest! {
        #[test]
        fn order_and_repetition_do_not_matter(a in replica(), b in replica(), c in replica()) {
            prop_assert_eq!(merged(&a, &b), merged(&b, &a));
            prop_assert_eq!(merged(&merged(&a, &b), &c), merged(&a, &merged(&b, &c)));
            prop_assert_eq!(merged(&a, &a), a.clone());
            prop_assert_eq!(merged(&merged(&a, &b), &b), merged(&a, &b));
        }
    }
}
