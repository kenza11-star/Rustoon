//! JavaScript bindings. Structured values cross as JSON text.

use rustoon_domain::{CoreError, ReaderSettings};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::Session;

fn js(error: CoreError) -> JsError {
    JsError::new(&error.to_string())
}

fn json<T: Serialize>(value: &T) -> Result<String, JsError> {
    serde_json::to_string(value).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen(js_name = Session)]
pub struct WebSession(Session);

#[wasm_bindgen(js_class = Session)]
impl WebSession {
    #[wasm_bindgen(constructor)]
    pub fn new(snapshot: Option<String>) -> Result<WebSession, JsError> {
        Session::new(snapshot.as_deref()).map(Self).map_err(js)
    }

    pub fn snapshot(&self) -> Result<String, JsError> {
        self.0.snapshot().map_err(js)
    }

    pub fn search(&self, query: &str) -> Result<String, JsError> {
        json(&self.0.search(query))
    }

    pub fn details(&self, content_id: &str) -> Result<String, JsError> {
        json(&self.0.details(content_id).map_err(js)?)
    }

    pub fn set_in_library(&self, content_id: &str, wanted: bool) -> Result<(), JsError> {
        self.0.set_in_library(content_id, wanted).map_err(js)
    }

    pub fn library(&self) -> Result<String, JsError> {
        json(&self.0.library().map_err(js)?)
    }

    pub fn history(&self) -> Result<String, JsError> {
        json(&self.0.history().map_err(js)?)
    }

    pub fn clear_history(&self, content_id: &str) -> Result<(), JsError> {
        self.0.clear_history(content_id).map_err(js)
    }

    pub fn open_chapter(&self, content_id: &str, chapter_id: &str) -> Result<String, JsError> {
        json(&self.0.open_chapter(content_id, chapter_id).map_err(js)?)
    }

    pub fn page_png(
        &self,
        content_id: &str,
        chapter_id: &str,
        index: u32,
    ) -> Result<Vec<u8>, JsError> {
        self.0.page_png(content_id, chapter_id, index).map_err(js)
    }

    pub fn save_progress(
        &self,
        content_id: &str,
        chapter_id: &str,
        page: u32,
        page_count: u32,
        offset: f32,
    ) -> Result<(), JsError> {
        self.0
            .save_progress(content_id, chapter_id, page, page_count, offset)
            .map_err(js)
    }

    pub fn toggle_bookmark(
        &self,
        content_id: &str,
        chapter_id: &str,
        page: u32,
    ) -> Result<bool, JsError> {
        self.0
            .toggle_bookmark(content_id, chapter_id, page)
            .map_err(js)
    }

    pub fn settings(&self) -> Result<String, JsError> {
        json(&self.0.settings().map_err(js)?)
    }

    pub fn save_settings(&self, settings: &str) -> Result<(), JsError> {
        let settings: ReaderSettings =
            serde_json::from_str(settings).map_err(|e| JsError::new(&e.to_string()))?;
        self.0.save_settings(&settings).map_err(js)
    }

    pub fn export_backup(&self) -> Result<String, JsError> {
        self.0.export_backup().map_err(js)
    }

    pub fn restore_backup(&self, backup: &str) -> Result<String, JsError> {
        json(&self.0.restore_backup(backup).map_err(js)?)
    }

    pub fn step(&self, page: u32, page_count: u32, right: bool) -> Result<String, JsError> {
        json(&self.0.step(page, page_count, right).map_err(js)?)
    }

    pub fn prefetch(&self, page: u32, page_count: u32) -> Vec<u32> {
        self.0.prefetch(page, page_count)
    }
}
