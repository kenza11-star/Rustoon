//! Page ordering, navigation and progress rules shared by every platform.
//! Nothing here decodes or draws images.

use rustoon_domain::{
    Chapter, CoreError, PageRef, ReadingDirection, ReadingMode, Result, SourceId,
};

/// Sorts pages and checks that they are numbered 0, 1, 2 … without gaps.
pub fn ordered_pages(mut pages: Vec<PageRef>) -> Result<Vec<PageRef>> {
    pages.sort_by_key(|p| p.index);
    let contiguous = pages
        .iter()
        .enumerate()
        .all(|(position, page)| page.index as usize == position);
    if contiguous {
        Ok(pages)
    } else {
        Err(CoreError::InvalidInput(
            "pages are duplicated or missing".into(),
        ))
    }
}

/// The half of the screen a tap or arrow key points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Page(u32),
    PreviousChapter,
    NextChapter,
}

/// Where a tap leads. Right-to-left mirrors the sides, but only when pages are
/// turned sideways: a vertical strip always advances to the right/bottom.
pub fn step(
    page: u32,
    page_count: u32,
    mode: ReadingMode,
    direction: ReadingDirection,
    side: Side,
) -> Step {
    let mirrored = mode == ReadingMode::Horizontal && direction == ReadingDirection::RightToLeft;
    let forward = (side == Side::Right) != mirrored;
    if forward {
        match page.checked_add(1) {
            Some(next) if next < page_count => Step::Page(next),
            _ => Step::NextChapter,
        }
    } else if page == 0 {
        Step::PreviousChapter
    } else {
        Step::Page(page.min(page_count) - 1)
    }
}

/// Pages worth preparing around `page`, nearest first. Always bounded.
pub fn prefetch_window(page: u32, page_count: u32, ahead: u32, behind: u32) -> Vec<u32> {
    let (ahead, behind) = (ahead.min(5), behind.min(5));
    (1..=ahead.max(behind))
        .flat_map(|distance| {
            let next = (distance <= ahead)
                .then(|| page.checked_add(distance))
                .flatten();
            let previous = (distance <= behind)
                .then(|| page.checked_sub(distance))
                .flatten();
            [next, previous]
        })
        .flatten()
        .filter(|&index| index < page_count)
        .collect()
}

/// The chapter `delta` places away in reading order.
pub fn adjacent_chapter(chapters: &[Chapter], current: &SourceId, delta: i32) -> Option<SourceId> {
    let position = chapters.iter().position(|c| &c.id == current)?;
    let target = position.checked_add_signed(delta as isize)?;
    chapters.get(target).map(|c| c.id.clone())
}

/// Scroll position inside a page as a fraction, safe for unmeasured pages.
pub fn page_offset(scrolled_px: f32, page_height_px: f32) -> f32 {
    if page_height_px > 0.0 && scrolled_px.is_finite() {
        (scrolled_px / page_height_px).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use rustoon_domain::PageSource;

    use super::*;

    fn page(index: u32) -> PageRef {
        PageRef {
            index,
            source: PageSource::Generated {
                seed: index.to_string(),
            },
        }
    }

    /// The same table is run by the web, desktop, Android and iOS test suites.
    #[test]
    fn shared_behaviour_cases() {
        let cases = include_str!("../../../tests/behavior/reader_steps.tsv");
        for line in cases
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split('\t').collect();
            let mode = if f[2] == "vertical" {
                ReadingMode::Vertical
            } else {
                ReadingMode::Horizontal
            };
            let direction = if f[3] == "rtl" {
                ReadingDirection::RightToLeft
            } else {
                ReadingDirection::LeftToRight
            };
            let side = if f[4] == "right" {
                Side::Right
            } else {
                Side::Left
            };
            let expected = match f[5] {
                "previous" => Step::PreviousChapter,
                "next" => Step::NextChapter,
                index => Step::Page(index.parse().unwrap()),
            };
            let (page, count) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            assert_eq!(
                step(page, count, mode, direction, side),
                expected,
                "case: {line}"
            );
        }
    }

    #[test]
    fn right_to_left_mirrors_paged_mode_only() {
        use ReadingDirection::RightToLeft as Rtl;
        assert_eq!(
            step(1, 3, ReadingMode::Horizontal, Rtl, Side::Left),
            Step::Page(2)
        );
        assert_eq!(
            step(1, 3, ReadingMode::Vertical, Rtl, Side::Left),
            Step::Page(0)
        );
    }

    #[test]
    fn chapter_boundaries() {
        let ltr = ReadingDirection::LeftToRight;
        let mode = ReadingMode::Horizontal;
        assert_eq!(step(0, 3, mode, ltr, Side::Left), Step::PreviousChapter);
        assert_eq!(step(2, 3, mode, ltr, Side::Right), Step::NextChapter);
    }

    #[test]
    fn prefetch_is_nearest_first_and_bounded() {
        assert_eq!(prefetch_window(2, 10, 2, 1), [3, 1, 4]);
        assert_eq!(prefetch_window(0, 2, 2, 1), [1]);
        assert_eq!(prefetch_window(50, 100, u32::MAX, u32::MAX).len(), 10);
    }

    proptest! {
        #[test]
        fn any_permutation_orders_the_same(order in Just((0u32..30).collect::<Vec<_>>()).prop_shuffle()) {
            let pages = ordered_pages(order.into_iter().map(page).collect()).unwrap();
            prop_assert!(pages.iter().map(|p| p.index).eq(0..30));
        }

        #[test]
        fn gaps_and_duplicates_are_rejected(missing in 0u32..9) {
            let pages: Vec<_> = (0..10).filter(|&i| i != missing).map(page).collect();
            prop_assert!(ordered_pages(pages).is_err());
        }

        #[test]
        fn steps_stay_inside_the_chapter(current in 0u32..200, count in 1u32..200, right: bool) {
            let side = if right { Side::Right } else { Side::Left };
            let result = step(current, count, ReadingMode::Horizontal, ReadingDirection::LeftToRight, side);
            if let Step::Page(target) = result {
                prop_assert!(target < count);
            }
        }

        #[test]
        fn prefetch_never_leaves_the_chapter(current in 0u32..100, count in 0u32..100) {
            let window = prefetch_window(current, count, 3, 2);
            prop_assert!(window.len() <= 5);
            prop_assert!(window.iter().all(|&i| i < count && i != current));
        }

        #[test]
        fn offsets_are_always_valid(scrolled in any::<f32>(), height in any::<f32>()) {
            let offset = page_offset(scrolled, height);
            prop_assert!((0.0..=1.0).contains(&offset));
        }
    }
}
