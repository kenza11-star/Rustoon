//! Phase 0 spike: does GPUI render in a browser? Not a production web app.

#![cfg_attr(target_family = "wasm", no_main)]

#[cfg(target_family = "wasm")]
mod web {
    use gpui::{App, Context, Window, WindowOptions, div, prelude::*, rgb};

    struct Hello {
        clicks: u32,
    }

    impl Render for Hello {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("root")
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(0x204060))
                .text_xl()
                .text_color(rgb(0xffffff))
                .child(format!("Rustoon web spike, clicks: {}", self.clicks))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.clicks += 1;
                    cx.notify();
                }))
        }
    }

    #[wasm_bindgen::prelude::wasm_bindgen(start)]
    pub fn start() {
        gpui_platform::web_init();
        gpui_platform::single_threaded_web().run(|cx: &mut App| {
            cx.open_window(WindowOptions::default(), |_, cx| {
                cx.new(|_| Hello { clicks: 0 })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    }
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    eprintln!("build for wasm32-unknown-unknown");
}
