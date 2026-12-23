//! Browse, library and history.

use gpui::{AnyElement, Context, SharedString, div, prelude::*};
use rustoon_core::ContentKey;

use super::{button, heading};
use crate::app::AppView;
use crate::state::Route;
use crate::theme;

struct Row {
    key: ContentKey,
    title: String,
    detail: String,
}

fn list(rows: Vec<Row>, empty: &str, cx: &mut Context<AppView>) -> AnyElement {
    div()
        .id("titles")
        .flex_1()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .when(rows.is_empty(), |this| {
            this.child(div().text_color(theme::muted()).child(empty.to_owned()))
        })
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            let key = row.key;
            button(
                ("title", index),
                SharedString::from(row.title),
                cx,
                move |this, cx| this.open(Route::Details(key.clone()), cx),
            )
            .child(div().text_sm().text_color(theme::muted()).child(row.detail))
        }))
        .into_any_element()
}

fn page(title: &str, body: impl IntoElement) -> AnyElement {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(div().p_3().child(heading(title.to_owned())))
        .child(body)
        .into_any_element()
}

fn rows<'a>(titles: impl Iterator<Item = &'a rustoon_core::Content>) -> Vec<Row> {
    titles
        .map(|c| Row {
            key: c.key.clone(),
            title: c.title.clone(),
            detail: c.authors.join(", "),
        })
        .collect()
}

pub fn browse(view: &AppView, cx: &mut Context<AppView>) -> AnyElement {
    let typed = if view.query.is_empty() {
        "Type to search".to_owned()
    } else {
        format!("Search: {}", view.query)
    };
    let body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .mx_3()
                .p_2()
                .rounded_md()
                .bg(theme::panel())
                .child(typed),
        )
        .when(view.searching, |this| {
            this.child(div().px_3().text_color(theme::muted()).child("Searching…"))
        })
        .children(view.failures.iter().map(|f| {
            div()
                .px_3()
                .text_color(theme::error())
                .child(format!("{} is unavailable: {}", f.provider_name, f.error))
        }))
        .child(list(rows(view.results.iter()), "No titles found", cx));
    page("Browse", body)
}

pub fn library(view: &AppView, cx: &mut Context<AppView>) -> AnyElement {
    let body = list(rows(view.library.iter()), "Your library is empty", cx);
    page("Library", body)
}

pub fn history(view: &AppView, cx: &mut Context<AppView>) -> AnyElement {
    let rows = view
        .history
        .iter()
        .map(|h| Row {
            key: h.content.key.clone(),
            title: h.content.title.clone(),
            detail: format!(
                "{}, page {} of {}",
                h.chapter_title,
                h.progress.page_index + 1,
                h.progress.page_count
            ),
        })
        .collect();
    page("History", list(rows, "No reading history", cx))
}
