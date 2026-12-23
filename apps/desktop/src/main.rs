//! Rustoon for the desktop, built with GPUI on the shared Rust core.

mod app;
mod backend;
mod state;
mod theme;
mod views;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};

fn main() -> std::process::ExitCode {
    let backend = match backend::Backend::open(backend::data_folder()) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("Rustoon cannot start: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1000.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| app::AppView::new(backend, cx));
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
                view
            },
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
    std::process::ExitCode::SUCCESS
}
