//! The reader. Only a window of pages around the current one is decoded.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::path::PathBuf;

use gpui::{
    AnyElement, ClickEvent, Context, ImageSource, ListAlignment, ListOffset, ListState, Task,
    Window, div, img, list, prelude::*, px,
};
use rustoon_core::{
    Chapter, ContentKey, ReadingMode, Side, SourceId, Step, adjacent_chapter, prefetch_window,
};

use super::button;
use crate::app::AppView;
use crate::backend::Backend;
use crate::state::{
    ReaderCommand, Route, direction_label, fit_label, mode_label, next_direction, next_fit,
    next_mode, page_size, reader_command, turn,
};
use crate::theme;

/// Pages further than this from the current one give up their decoded image.
const KEEP_AROUND: u32 = 4;
const PLACEHOLDER: (u32, u32) = (800, 1200);

pub struct ReaderState {
    content: ContentKey,
    chapter: SourceId,
    chapters: Vec<Chapter>,
    count: u32,
    page: u32,
    offset: f32,
    /// A saved scroll position waiting for its page to be measured.
    resume: bool,
    files: BTreeMap<u32, Result<PathBuf, String>>,
    sizes: HashMap<u32, (u32, u32)>,
    pending: HashMap<u32, Task<()>>,
    list: ListState,
    view: (f32, f32),
    opening: Option<Task<()>>,
}

impl ReaderState {
    pub fn save(&self, backend: &Backend) {
        if self.page < self.count {
            // A failed write only loses the position; reading goes on.
            let _ = backend.app.reader.save_progress(
                self.content.clone(),
                self.chapter.clone(),
                self.page,
                self.count,
                self.offset,
            );
        }
    }

    fn size_of(&self, index: u32) -> (u32, u32) {
        self.sizes.get(&index).copied().unwrap_or(PLACEHOLDER)
    }
}

pub fn open(view: &mut AppView, content: ContentKey, chapter: SourceId, cx: &mut Context<AppView>) {
    let chapters = view
        .backend
        .app
        .stored_chapters(&content)
        .unwrap_or_default();
    let saved = view
        .backend
        .app
        .reader
        .progress(&content, &chapter)
        .ok()
        .flatten();
    let list = ListState::new(0, ListAlignment::Top, px(600.));
    let entity = cx.entity().downgrade();
    list.set_scroll_handler(move |event, _, cx| {
        let visible = event.visible_range.clone();
        let entity = entity.clone();
        // The list is still borrowed while this runs.
        cx.defer(move |cx| {
            entity
                .update(cx, |this, cx| scrolled(this, visible, cx))
                .ok();
        });
    });
    let (key, id) = (content.clone(), chapter.clone());
    let job = view
        .backend
        .run(move |app| async move { app.pages(&key, &id).await.map(|p| p.len() as u32) });
    let opening = cx.spawn(async move |this, cx| {
        let Ok(count) = job.await else { return };
        this.update(cx, |this, cx| {
            let Some(reader) = &mut this.reader else {
                return;
            };
            reader.opening = None;
            match count {
                Ok(count) => {
                    reader.count = count;
                    reader.page = reader.page.min(count.saturating_sub(1));
                    reader.list.reset(count as usize);
                    reader.list.scroll_to(ListOffset {
                        item_ix: reader.page as usize,
                        offset_in_item: px(0.),
                    });
                    request(this, 0..0, cx);
                }
                Err(error) => this.report(error),
            }
            cx.notify();
        })
        .ok();
    });
    view.reader = Some(ReaderState {
        content,
        chapter,
        chapters,
        count: 0,
        page: saved.as_ref().map_or(0, |p| p.page_index),
        offset: saved.as_ref().map_or(0.0, |p| p.page_offset),
        resume: saved.is_some_and(|p| p.page_offset > 0.0),
        files: BTreeMap::new(),
        sizes: HashMap::new(),
        pending: HashMap::new(),
        list,
        view: (900.0, 700.0),
        opening: Some(opening),
    });
}

/// Loads the pages that are needed now and releases the ones far away.
fn request(view: &mut AppView, visible: Range<usize>, cx: &mut Context<AppView>) {
    let Some(reader) = &mut view.reader else {
        return;
    };
    if reader.count == 0 {
        return;
    }
    let mut wanted = vec![reader.page];
    wanted.extend(prefetch_window(reader.page, reader.count, 2, 1));
    wanted.extend(
        visible
            .map(|i| i as u32)
            .filter(|i| *i < reader.count)
            .take(8),
    );

    let near = |index: u32| index.abs_diff(reader.page) <= KEEP_AROUND || wanted.contains(&index);
    let stale: Vec<u32> = reader.files.keys().copied().filter(|i| !near(*i)).collect();
    for index in stale {
        if let Some(Ok(path)) = reader.files.remove(&index) {
            ImageSource::from(path).remove_asset(cx);
        }
    }
    // Cancels downloads for pages that were skipped past.
    reader.pending.retain(|index, _| near(*index));

    for index in wanted {
        if reader.files.contains_key(&index) || reader.pending.contains_key(&index) {
            continue;
        }
        let (key, chapter) = (reader.content.clone(), reader.chapter.clone());
        let job = view.backend.run(move |app| async move {
            let path = app
                .page_file(&key, &chapter, index)
                .await
                .map_err(|e| e.to_string())?;
            match image::ImageReader::open(&path)
                .and_then(|r| r.with_guessed_format())
                .map_err(|e| e.to_string())?
                .into_dimensions()
            {
                Ok(size) => Ok((path, size)),
                Err(error) => {
                    // The next attempt produces the file again.
                    let _ = app.discard_page_file(&key, &chapter, index).await;
                    Err(error.to_string())
                }
            }
        });
        let task = cx.spawn(async move |this, cx| {
            let Ok(loaded) = job.await else { return };
            this.update(cx, |this, cx| arrived(this, index, loaded, cx))
                .ok();
        });
        reader.pending.insert(index, task);
    }
}

fn arrived(
    view: &mut AppView,
    index: u32,
    loaded: Result<(PathBuf, (u32, u32)), String>,
    cx: &mut Context<AppView>,
) {
    let fit = view.settings.fit;
    let Some(reader) = &mut view.reader else {
        return;
    };
    reader.pending.remove(&index);
    match loaded {
        Ok((path, size)) => {
            reader.sizes.insert(index, size);
            reader.files.insert(index, Ok(path));
        }
        Err(error) => {
            reader.files.insert(index, Err(error));
        }
    }
    let at = index as usize;
    reader.list.remeasure_items(at..at + 1);
    if reader.resume && index == reader.page {
        reader.resume = false;
        let (_, height) = page_size(reader.size_of(index), reader.view, fit);
        reader.list.scroll_to(ListOffset {
            item_ix: at,
            offset_in_item: px(reader.offset * height),
        });
    }
    cx.notify();
}

/// The user scrolled the vertical strip.
fn scrolled(view: &mut AppView, visible: Range<usize>, cx: &mut Context<AppView>) {
    let fit = view.settings.fit;
    let Some(reader) = &mut view.reader else {
        return;
    };
    let top = reader.list.logical_scroll_top();
    let at_end = reader.list.is_scrolled_to_end() == Some(true);
    let (page, offset) = if at_end {
        (reader.count.saturating_sub(1), 0.0)
    } else {
        let index = (top.item_ix as u32).min(reader.count.saturating_sub(1));
        let (_, height) = page_size(reader.size_of(index), reader.view, fit);
        let offset = f32::from(top.offset_in_item) / height.max(1.0);
        (index, offset.clamp(0.0, 1.0))
    };
    let moved = page != reader.page;
    reader.page = page;
    reader.offset = offset;
    reader.resume = false;
    if moved {
        reader.save(&view.backend);
    }
    request(view, visible, cx);
    cx.notify();
}

fn go_to(view: &mut AppView, page: u32, cx: &mut Context<AppView>) {
    let Some(reader) = &mut view.reader else {
        return;
    };
    reader.page = page.min(reader.count.saturating_sub(1));
    reader.offset = 0.0;
    reader.resume = false;
    reader.list.scroll_to(ListOffset {
        item_ix: reader.page as usize,
        offset_in_item: px(0.),
    });
    reader.save(&view.backend);
    request(view, 0..0, cx);
    cx.notify();
}

fn change_chapter(view: &mut AppView, delta: i32, cx: &mut Context<AppView>) {
    let Some(reader) = &view.reader else { return };
    let Some(chapter) = adjacent_chapter(&reader.chapters, &reader.chapter, delta) else {
        return;
    };
    let content = reader.content.clone();
    view.leave_reader();
    view.nav.replace(Route::Reader { content, chapter });
    view.enter(cx);
}

fn turn_page(view: &mut AppView, side: Side, arrow: bool, cx: &mut Context<AppView>) {
    let Some(reader) = &view.reader else { return };
    if reader.count == 0 {
        return;
    }
    match turn(reader.page, reader.count, &view.settings, side, arrow) {
        Step::Page(page) => go_to(view, page, cx),
        Step::NextChapter => change_chapter(view, 1, cx),
        Step::PreviousChapter => change_chapter(view, -1, cx),
    }
}

fn run(view: &mut AppView, command: ReaderCommand, arrow: bool, cx: &mut Context<AppView>) {
    let mut settings = view.settings.clone();
    match command {
        ReaderCommand::Turn(side) => return turn_page(view, side, arrow, cx),
        ReaderCommand::Scroll(fraction) => {
            let Some(reader) = &view.reader else { return };
            let forward = fraction > 0.0;
            if forward && reader.list.is_scrolled_to_end() == Some(true) {
                return change_chapter(view, 1, cx);
            }
            reader.list.scroll_by(px(reader.view.1 * fraction));
            let first = reader.list.logical_scroll_top().item_ix;
            return scrolled(view, first..first + 3, cx);
        }
        ReaderCommand::First => return go_to(view, 0, cx),
        ReaderCommand::Last => return go_to(view, u32::MAX, cx),
        ReaderCommand::Back => return view.back(cx),
        ReaderCommand::CycleMode => settings.mode = next_mode(settings.mode),
        ReaderCommand::CycleDirection => settings.direction = next_direction(settings.direction),
        ReaderCommand::CycleFit => settings.fit = next_fit(settings.fit),
    }
    view.save_settings(settings, cx);
    if let Some(reader) = &view.reader {
        reader.list.remeasure();
    }
}

pub fn on_key(view: &mut AppView, key: &str, _: &mut Window, cx: &mut Context<AppView>) {
    if let Some(command) = reader_command(key, view.settings.mode) {
        run(view, command, matches!(key, "left" | "right"), cx);
    }
}

fn page_element(
    index: u32,
    file: Option<&Result<PathBuf, String>>,
    (width, height): (f32, f32),
) -> AnyElement {
    let frame = div()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center();
    match file {
        Some(Ok(path)) => frame
            .child(img(path.clone()).w(px(width)).h(px(height)))
            .into_any_element(),
        Some(Err(error)) => frame
            .text_color(theme::error())
            .child(format!("Page {}: {error}", index + 1))
            .into_any_element(),
        None => frame
            .text_color(theme::muted())
            .child(format!("Loading page {}…", index + 1))
            .into_any_element(),
    }
}

pub fn render(view: &mut AppView, window: &mut Window, cx: &mut Context<AppView>) -> AnyElement {
    let settings = view.settings.clone();
    let viewport = window.viewport_size();
    let size = (f32::from(viewport.width), f32::from(viewport.height) - 56.0);
    let toolbar = div()
        .h(px(56.))
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .bg(theme::panel())
        .child(button("back", "Back", cx, |this, cx| this.back(cx)))
        .child(button(
            "mode",
            format!("{} (M)", mode_label(settings.mode)),
            cx,
            |this, cx| run(this, ReaderCommand::CycleMode, false, cx),
        ))
        .child(button(
            "direction",
            format!("{} (D)", direction_label(settings.direction)),
            cx,
            |this, cx| run(this, ReaderCommand::CycleDirection, false, cx),
        ))
        .child(button(
            "fit",
            format!("{} (F)", fit_label(settings.fit)),
            cx,
            |this, cx| run(this, ReaderCommand::CycleFit, false, cx),
        ))
        .child(button("previous", "Previous chapter", cx, |this, cx| {
            change_chapter(this, -1, cx)
        }))
        .child(button("next", "Next chapter", cx, |this, cx| {
            change_chapter(this, 1, cx)
        }));

    let message = view.message.clone();
    let Some(reader) = &mut view.reader else {
        return div().into_any_element();
    };
    reader.view = size;
    let status = if reader.opening.is_some() {
        "Loading…".to_owned()
    } else if reader.count == 0 {
        "No pages".to_owned()
    } else {
        format!("Page {} of {}", reader.page + 1, reader.count)
    };
    let body = if settings.mode == ReadingMode::Vertical {
        let files: BTreeMap<_, _> = reader.files.clone();
        let sizes = reader.sizes.clone();
        list(reader.list.clone(), move |index, _, _| {
            let index = index as u32;
            let natural = sizes.get(&index).copied().unwrap_or(PLACEHOLDER);
            div()
                .w_full()
                .flex()
                .justify_center()
                .child(page_element(
                    index,
                    files.get(&index),
                    page_size(natural, size, settings.fit),
                ))
                .into_any_element()
        })
        .size_full()
        .into_any_element()
    } else {
        let page = reader.page;
        let drawn = page_size(reader.size_of(page), size, settings.fit);
        div()
            .id("paged")
            .size_full()
            .overflow_scroll()
            .flex()
            .justify_center()
            .child(page_element(page, reader.files.get(&page), drawn))
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                let x = f32::from(event.position().x);
                if x < size.0 / 3.0 {
                    turn_page(this, Side::Left, true, cx);
                } else if x > size.0 * 2.0 / 3.0 {
                    turn_page(this, Side::Right, true, cx);
                }
            }))
            .into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(toolbar.child(div().flex_1()).child(status))
        .children(message.map(|m| div().p_2().text_color(theme::error()).child(m)))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .bg(theme::reader_background(settings.background))
                .child(body),
        )
        .into_any_element()
}
