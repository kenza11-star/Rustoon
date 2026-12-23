//! Reader rules exposed as plain functions, so Kotlin and Swift do not
//! re-implement them.

use rustoon_core as core;

use crate::types::{ReadingDirection, ReadingMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TapSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TapStep {
    Page { index: u32 },
    PreviousChapter,
    NextChapter,
}

#[uniffi::export]
pub fn tap_step(
    page: u32,
    page_count: u32,
    mode: ReadingMode,
    direction: ReadingDirection,
    side: TapSide,
) -> TapStep {
    let side = match side {
        TapSide::Left => core::Side::Left,
        TapSide::Right => core::Side::Right,
    };
    match core::step(page, page_count, mode.into(), direction.into(), side) {
        core::Step::Page(index) => TapStep::Page { index },
        core::Step::PreviousChapter => TapStep::PreviousChapter,
        core::Step::NextChapter => TapStep::NextChapter,
    }
}

/// Neighbouring pages worth loading ahead of time: two forward, one back.
#[uniffi::export]
pub fn prefetch_pages(page: u32, page_count: u32) -> Vec<u32> {
    core::prefetch_window(page, page_count, 2, 1)
}
