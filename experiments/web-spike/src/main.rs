//! Feasibility spike: what does GPUI give us in a browser? Not a product.

#![cfg_attr(target_family = "wasm", no_main)]

#[cfg(target_family = "wasm")]
mod web {
    use std::borrow::Cow;
    use std::sync::Arc;

    use gpui::{
        App, Context, FocusHandle, Image, ImageFormat, KeyDownEvent, Window, WindowOptions, div,
        img, prelude::*, px, rgb,
    };
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console, js_name = log)]
        fn console_log(message: &str);
        #[wasm_bindgen(js_namespace = performance, js_name = now)]
        fn now_ms() -> f64;
    }

    struct Spike {
        focus: FocusHandle,
        page: Arc<Image>,
        clicks: u32,
        keys: String,
        rendered: bool,
    }

    impl Render for Spike {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if !self.rendered {
                self.rendered = true;
                console_log(&format!("first-render-ms {:.0}", now_ms()));
            }
            div()
                .size_full()
                .flex()
                .flex_col()
                .font_family("DejaVu Sans")
                .bg(rgb(0x204060))
                .text_color(rgb(0xffffff))
                .track_focus(&self.focus)
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    this.keys.push_str(&event.keystroke.key);
                    this.keys.push(' ');
                    cx.notify();
                }))
                .child(
                    div()
                        .id("button")
                        .p_3()
                        .child(format!("clicks: {}  keys: {}", self.clicks, self.keys))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clicks += 1;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id("strip")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .children((0..5).map(|_| img(self.page.clone()).flex_shrink_0().w(px(200.)).h(px(150.)))),
                )
        }
    }

    /// The browser offers no system fonts, so the page passes one in.
    #[wasm_bindgen]
    pub fn start(font: Vec<u8>, page_png: Vec<u8>) {
        gpui_platform::web_init();
        gpui_platform::single_threaded_web().run(move |cx: &mut App| {
            if let Err(error) = cx.text_system().add_fonts(vec![Cow::Owned(font)]) {
                console_log(&format!("font error: {error}"));
            }
            let page = Arc::new(Image::from_bytes(ImageFormat::Png, page_png));
            cx.open_window(WindowOptions::default(), |window, cx| {
                let view = cx.new(|cx| Spike {
                    focus: cx.focus_handle(),
                    page,
                    clicks: 0,
                    keys: String::new(),
                    rendered: false,
                });
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
                view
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
