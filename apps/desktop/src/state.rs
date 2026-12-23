//! Navigation and reader decisions, independent of GPUI so they can be tested.

use rustoon_core::{
    ContentKey, FitMode, ReaderSettings, ReadingDirection, ReadingMode, Side, SourceId, Step,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Browse,
    Library,
    History,
    Settings,
    Details(ContentKey),
    Reader {
        content: ContentKey,
        chapter: SourceId,
    },
}

#[derive(Debug)]
pub struct Navigation(Vec<Route>);

impl Default for Navigation {
    fn default() -> Self {
        Self(vec![Route::Browse])
    }
}

impl Navigation {
    pub fn current(&self) -> &Route {
        self.0.last().unwrap_or(&Route::Browse)
    }

    /// Switches to a sidebar section, dropping the history.
    pub fn reset(&mut self, route: Route) {
        self.0 = vec![route];
    }

    pub fn open(&mut self, route: Route) {
        self.0.push(route);
    }

    /// Changes chapter without growing the history.
    pub fn replace(&mut self, route: Route) {
        self.0.pop();
        self.0.push(route);
    }

    pub fn back(&mut self) -> bool {
        let can = self.0.len() > 1;
        if can {
            self.0.pop();
        }
        can
    }
}

/// What a key press asks of the reader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReaderCommand {
    Turn(Side),
    /// Vertical mode only: move by a fraction of the window.
    Scroll(f32),
    First,
    Last,
    CycleMode,
    CycleDirection,
    CycleFit,
    Back,
}

pub fn reader_command(key: &str, mode: ReadingMode) -> Option<ReaderCommand> {
    use ReaderCommand::*;
    let vertical = mode == ReadingMode::Vertical;
    Some(match key {
        "left" => Turn(Side::Left),
        "right" => Turn(Side::Right),
        "down" if vertical => Scroll(0.15),
        "up" if vertical => Scroll(-0.15),
        "pagedown" | "space" if vertical => Scroll(0.85),
        "pageup" if vertical => Scroll(-0.85),
        // These keys ignore the reading direction: see [`turn`].
        "pagedown" | "space" | "down" => Turn(Side::Right),
        "pageup" | "up" => Turn(Side::Left),
        "home" => First,
        "end" => Last,
        "m" => CycleMode,
        "d" => CycleDirection,
        "f" => CycleFit,
        "escape" | "backspace" => Back,
        _ => return None,
    })
}

/// Like [`rustoon_core::step`], but only the left and right arrows are mirrored
/// by the reading direction. Space, Page Down and Down always move forward.
pub fn turn(
    page: u32,
    count: u32,
    settings: &ReaderSettings,
    side: Side,
    key_is_arrow: bool,
) -> Step {
    let direction = if key_is_arrow {
        settings.direction
    } else {
        ReadingDirection::LeftToRight
    };
    rustoon_core::step(page, count, settings.mode, direction, side)
}

pub fn next_mode(mode: ReadingMode) -> ReadingMode {
    match mode {
        ReadingMode::Vertical => ReadingMode::Horizontal,
        ReadingMode::Horizontal => ReadingMode::Vertical,
    }
}

pub fn next_direction(direction: ReadingDirection) -> ReadingDirection {
    match direction {
        ReadingDirection::LeftToRight => ReadingDirection::RightToLeft,
        ReadingDirection::RightToLeft => ReadingDirection::LeftToRight,
    }
}

pub fn next_fit(fit: FitMode) -> FitMode {
    match fit {
        FitMode::Width => FitMode::Height,
        FitMode::Height => FitMode::Screen,
        FitMode::Screen => FitMode::Width,
    }
}

pub fn mode_label(mode: ReadingMode) -> &'static str {
    match mode {
        ReadingMode::Vertical => "Vertical",
        ReadingMode::Horizontal => "Paged",
    }
}

pub fn direction_label(direction: ReadingDirection) -> &'static str {
    match direction {
        ReadingDirection::LeftToRight => "Left to right",
        ReadingDirection::RightToLeft => "Right to left",
    }
}

pub fn fit_label(fit: FitMode) -> &'static str {
    match fit {
        FitMode::Width => "Fit width",
        FitMode::Height => "Fit height",
        FitMode::Screen => "Fit screen",
    }
}

/// Size at which a page of `natural` pixels is drawn inside `view`.
pub fn page_size(natural: (u32, u32), view: (f32, f32), fit: FitMode) -> (f32, f32) {
    let (width, height) = (natural.0.max(1) as f32, natural.1.max(1) as f32);
    let scale = match fit {
        // A readable column: wide windows do not stretch pages without limit.
        FitMode::Width => view.0.min(900.0) / width,
        FitMode::Height => view.1 / height,
        FitMode::Screen => (view.0 / width).min(view.1 / height),
    };
    (width * scale, height * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_keeps_a_root() {
        let mut nav = Navigation::default();
        assert!(!nav.back());
        nav.open(Route::Settings);
        nav.replace(Route::Library);
        assert_eq!(nav.current(), &Route::Library);
        assert!(nav.back());
        assert_eq!(nav.current(), &Route::Browse);
    }

    #[test]
    fn arrows_mirror_right_to_left_but_space_does_not() {
        let settings = ReaderSettings {
            mode: ReadingMode::Horizontal,
            direction: ReadingDirection::RightToLeft,
            ..Default::default()
        };
        assert_eq!(turn(1, 5, &settings, Side::Left, true), Step::Page(2));
        assert_eq!(turn(1, 5, &settings, Side::Right, false), Step::Page(2));
    }

    /// The shared table, through the arrow-key path the reader uses.
    #[test]
    fn shared_behaviour_cases() {
        let cases = include_str!("../../../tests/behavior/reader_steps.tsv");
        for line in cases
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split('\t').collect();
            let settings = ReaderSettings {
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
                turn(page, count, &settings, side, true),
                expected,
                "case: {line}"
            );
        }
    }

    #[test]
    fn pages_fit_the_window() {
        assert_eq!(
            page_size((800, 1200), (400.0, 900.0), FitMode::Width),
            (400.0, 600.0)
        );
        assert_eq!(
            page_size((800, 1200), (900.0, 600.0), FitMode::Height),
            (400.0, 600.0)
        );
        assert_eq!(
            page_size((800, 1200), (200.0, 900.0), FitMode::Screen),
            (200.0, 300.0)
        );
    }
}
