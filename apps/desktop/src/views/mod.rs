pub mod details;
pub mod lists;
pub mod reader;
pub mod settings;

use gpui::{AnyElement, ClickEvent, Context, Div, SharedString, Stateful, div, prelude::*, px};

use crate::app::AppView;
use crate::state::Route;
use crate::theme;

/// A clickable box with a hover color.
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    cx: &mut Context<AppView>,
    action: impl Fn(&mut AppView, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_2()
        .rounded_md()
        .bg(theme::panel())
        .hover(|s| s.bg(theme::hover()))
        .cursor_pointer()
        .child(label.into())
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| action(this, cx)))
}

pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_xl()
        .text_color(theme::accent())
        .child(text.into())
}

pub fn sidebar(view: &AppView, cx: &mut Context<AppView>) -> AnyElement {
    let entries = [
        ("Browse", Route::Browse),
        ("Library", Route::Library),
        ("History", Route::History),
        ("Settings", Route::Settings),
    ];
    div()
        .w(px(170.))
        .h_full()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .bg(theme::panel())
        .child(heading("Rustoon"))
        .children(entries.into_iter().map(|(label, route)| {
            let selected = view.nav.current() == &route;
            button(label, label, cx, move |this, cx| {
                this.show(route.clone(), cx)
            })
            .when(selected, |b| {
                b.bg(theme::hover()).text_color(theme::accent())
            })
        }))
        .into_any_element()
}
