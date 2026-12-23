use gpui::{AnyElement, Context, div, prelude::*};
use rustoon_core::{Background, ReaderSettings};

use super::{button, heading};
use crate::app::AppView;
use crate::state::{direction_label, fit_label, mode_label, next_direction, next_fit, next_mode};
use crate::theme;

fn next_background(background: Background) -> Background {
    match background {
        Background::Black => Background::Gray,
        Background::Gray => Background::White,
        Background::White => Background::Black,
    }
}

pub fn render(view: &AppView, cx: &mut Context<AppView>) -> AnyElement {
    let s = view.settings.clone();
    let mut choice = |id: &'static str, label: String, next: ReaderSettings| {
        button(id, label, cx, move |this, cx| {
            this.save_settings(next.clone(), cx)
        })
    };
    let reader = [
        choice(
            "mode",
            format!("Reading mode: {}", mode_label(s.mode)),
            ReaderSettings {
                mode: next_mode(s.mode),
                ..s.clone()
            },
        ),
        choice(
            "direction",
            format!("Direction: {}", direction_label(s.direction)),
            ReaderSettings {
                direction: next_direction(s.direction),
                ..s.clone()
            },
        ),
        choice(
            "fit",
            format!("Page fit: {}", fit_label(s.fit)),
            ReaderSettings {
                fit: next_fit(s.fit),
                ..s.clone()
            },
        ),
        choice(
            "background",
            format!("Background: {:?}", s.background),
            ReaderSettings {
                background: next_background(s.background),
                ..s.clone()
            },
        ),
    ];
    let providers: Vec<_> = view
        .providers
        .iter()
        .enumerate()
        .map(|(index, provider)| {
            let id = provider.id.clone();
            let enabled = provider.enabled;
            let label = format!("{}: {}", provider.name, if enabled { "on" } else { "off" });
            button(("provider", index), label, cx, move |this, cx| {
                match this.backend.app.set_provider_enabled(&id, !enabled) {
                    Ok(()) => this.enter(cx),
                    Err(error) => this.report(error),
                }
                cx.notify();
            })
            .child(
                div()
                    .text_sm()
                    .text_color(theme::muted())
                    .child(provider.attribution.clone()),
            )
        })
        .collect();
    let cache = button("clear", "Clear page cache", cx, |this, cx| {
        match this.backend.app.clear_cache() {
            Ok(()) => this.enter(cx),
            Err(error) => this.report(error),
        }
        cx.notify();
    });
    div()
        .id("settings")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .child(heading("Reader"))
        .children(reader)
        .child(heading("Sources"))
        .children(providers)
        .child(heading("Storage"))
        .child(format!(
            "Page cache: {:.1} MB",
            view.cache_bytes as f64 / (1024.0 * 1024.0)
        ))
        .child(cache)
        .into_any_element()
}
