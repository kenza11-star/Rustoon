use gpui::{AnyElement, Context, SharedString, div, prelude::*};

use super::{button, heading};
use crate::app::AppView;
use crate::state::Route;
use crate::theme;

pub fn render(view: &AppView, cx: &mut Context<AppView>) -> AnyElement {
    let Some(content) = &view.details else {
        return div().p_3().child("Loading…").into_any_element();
    };
    let key = content.key.clone();
    let library_label = if view.in_library {
        "Remove from library"
    } else {
        "Add to library"
    };
    div()
        .id("details")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .child(
            div()
                .flex()
                .gap_2()
                .child(button("back", "Back", cx, |this, cx| this.back(cx)))
                .child(button("library", library_label, cx, {
                    let key = key.clone();
                    move |this, cx| this.toggle_library(&key, cx)
                })),
        )
        .child(heading(content.title.clone()))
        .children(content.description.clone())
        .child(
            div().text_sm().text_color(theme::muted()).child(
                content
                    .license
                    .attribution
                    .clone()
                    .unwrap_or_else(|| content.license.name.clone()),
            ),
        )
        .children(view.chapters.iter().enumerate().map(|(index, chapter)| {
            let route = Route::Reader {
                content: key.clone(),
                chapter: chapter.id.clone(),
            };
            button(
                ("chapter", index),
                SharedString::from(chapter.title.clone()),
                cx,
                move |this, cx| this.open(route.clone(), cx),
            )
        }))
        .into_any_element()
}
