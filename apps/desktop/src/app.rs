//! The root view: owns navigation, the loaded screen data and keyboard input.

use std::time::Duration;

use gpui::{Context, FocusHandle, KeyDownEvent, Render, Task, Window, div, prelude::*, px};
use rustoon_core::{
    Chapter, Content, ContentKey, HistoryItem, ProviderInfo, ReaderSettings, SearchFailure,
};

use crate::backend::Backend;
use crate::state::{Navigation, Route};
use crate::theme;
use crate::views::{self, reader::ReaderState};

pub struct AppView {
    pub backend: Backend,
    pub nav: Navigation,
    pub focus: FocusHandle,
    pub settings: ReaderSettings,
    pub query: String,
    pub results: Vec<Content>,
    pub failures: Vec<SearchFailure>,
    pub searching: bool,
    pub library: Vec<Content>,
    pub history: Vec<HistoryItem>,
    pub details: Option<Content>,
    pub chapters: Vec<Chapter>,
    pub in_library: bool,
    pub providers: Vec<ProviderInfo>,
    pub cache_bytes: u64,
    pub reader: Option<ReaderState>,
    pub message: Option<String>,
    /// Dropping the task cancels the load it stands for.
    loading: Option<Task<()>>,
}

impl AppView {
    pub fn new(backend: Backend, cx: &mut Context<Self>) -> Self {
        let settings = backend.app.settings.reader().unwrap_or_default();
        let mut view = Self {
            backend,
            nav: Navigation::default(),
            focus: cx.focus_handle(),
            settings,
            query: String::new(),
            results: Vec::new(),
            failures: Vec::new(),
            searching: false,
            library: Vec::new(),
            history: Vec::new(),
            details: None,
            chapters: Vec::new(),
            in_library: false,
            providers: Vec::new(),
            cache_bytes: 0,
            reader: None,
            message: None,
            loading: None,
        };
        view.enter(cx);
        view
    }

    pub fn show(&mut self, route: Route, cx: &mut Context<Self>) {
        self.leave_reader();
        self.nav.reset(route);
        self.enter(cx);
    }

    pub fn open(&mut self, route: Route, cx: &mut Context<Self>) {
        self.nav.open(route);
        self.enter(cx);
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        self.leave_reader();
        if self.nav.back() {
            self.enter(cx);
        }
    }

    pub fn leave_reader(&mut self) {
        if let Some(reader) = &self.reader {
            reader.save(&self.backend);
        }
        self.reader = None;
    }

    pub fn report(&mut self, error: impl std::fmt::Display) {
        self.message = Some(error.to_string());
    }

    /// Loads whatever the current route shows.
    pub fn enter(&mut self, cx: &mut Context<Self>) {
        self.message = None;
        self.loading = None;
        match self.nav.current().clone() {
            Route::Browse => self.search(Duration::ZERO, cx),
            Route::Library => match self.backend.app.library.entries() {
                Ok(entries) => self.library = entries.into_iter().map(|e| e.content).collect(),
                Err(error) => self.report(error),
            },
            Route::History => match self.backend.app.history(100) {
                Ok(history) => self.history = history,
                Err(error) => self.report(error),
            },
            Route::Settings => {
                match self.backend.app.providers() {
                    Ok(providers) => self.providers = providers,
                    Err(error) => self.report(error),
                }
                self.cache_bytes = self.backend.app.cache_size_bytes().unwrap_or(0);
            }
            Route::Details(key) => self.load_details(key, cx),
            Route::Reader { content, chapter } => {
                self.reader = None;
                views::reader::open(self, content, chapter, cx);
            }
        }
        cx.notify();
    }

    pub fn search(&mut self, delay: Duration, cx: &mut Context<Self>) {
        self.searching = true;
        let query = self.query.clone();
        let job = self.backend.run(move |app| async move {
            tokio::time::sleep(delay).await;
            app.search(None, &query, None).await
        });
        self.loading = Some(cx.spawn(async move |this, cx| {
            let Ok(found) = job.await else { return };
            this.update(cx, |this, cx| {
                this.searching = false;
                match found {
                    Ok(outcome) => {
                        this.results = outcome.results;
                        this.failures = outcome.failures;
                    }
                    Err(error) => this.report(error),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn load_details(&mut self, key: ContentKey, cx: &mut Context<Self>) {
        self.details = self.backend.app.content(&key).ok();
        self.chapters = self.backend.app.stored_chapters(&key).unwrap_or_default();
        self.in_library = self.backend.app.library.contains(&key).unwrap_or(false);
        let job = self.backend.run(move |app| async move {
            let details = app.details(&key).await?;
            let chapters = app.chapters(&key).await?;
            Ok::<_, rustoon_core::CoreError>((details, chapters))
        });
        self.loading = Some(cx.spawn(async move |this, cx| {
            let Ok(loaded) = job.await else { return };
            this.update(cx, |this, cx| {
                match loaded {
                    Ok((details, chapters)) => {
                        this.details = Some(details);
                        this.chapters = chapters;
                    }
                    Err(error) => this.report(error),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn toggle_library(&mut self, key: &ContentKey, cx: &mut Context<Self>) {
        let library = &self.backend.app.library;
        let result = if self.in_library {
            library.remove(key)
        } else {
            library.add(key)
        };
        match result {
            Ok(()) => self.in_library = !self.in_library,
            Err(error) => self.report(error),
        }
        cx.notify();
    }

    pub fn save_settings(&mut self, settings: ReaderSettings, cx: &mut Context<Self>) {
        self.settings = settings;
        if let Err(error) = self.backend.app.settings.save_reader(&self.settings) {
            self.report(error);
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        if stroke.modifiers.control || stroke.modifiers.platform {
            return;
        }
        match self.nav.current() {
            Route::Reader { .. } => views::reader::on_key(self, &stroke.key, window, cx),
            Route::Browse => {
                if stroke.key == "backspace" {
                    self.query.pop();
                } else if stroke.key == "escape" {
                    self.query.clear();
                } else if let Some(typed) = stroke.key_char.as_deref()
                    && !typed.chars().any(char::is_control)
                    && self.query.len() < 100
                {
                    self.query.push_str(typed);
                } else {
                    return;
                }
                self.search(Duration::from_millis(300), cx);
                cx.notify();
            }
            _ if stroke.key == "escape" || stroke.key == "backspace" => self.back(cx),
            _ => {}
        }
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .size_full()
            .flex()
            .bg(theme::background())
            .text_color(theme::text())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key));
        if matches!(self.nav.current(), Route::Reader { .. }) {
            return root.child(views::reader::render(self, window, cx));
        }
        let content = match self.nav.current() {
            Route::Browse => views::lists::browse(self, cx),
            Route::Library => views::lists::library(self, cx),
            Route::History => views::lists::history(self, cx),
            Route::Settings => views::settings::render(self, cx),
            Route::Details(_) => views::details::render(self, cx),
            Route::Reader { .. } => div().into_any_element(),
        };
        root.child(views::sidebar(self, cx)).child(
            div()
                .flex_1()
                .h_full()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .when_some(self.message.clone(), |this, message| {
                    this.child(div().p_3().text_color(theme::error()).child(message))
                })
                .child(content),
        )
    }
}
