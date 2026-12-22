use std::sync::Arc;

use rustoon_domain::{ReaderSettings, Result};

use crate::SettingsStore;

pub struct SettingsService<S> {
    store: Arc<S>,
}

impl<S: SettingsStore> SettingsService<S> {
    pub fn new(store: Arc<S>) -> Self {
        Self { store }
    }

    pub fn reader(&self) -> Result<ReaderSettings> {
        self.store.reader_settings()
    }

    pub fn save_reader(&self, settings: &ReaderSettings) -> Result<()> {
        self.store.save_reader_settings(settings)
    }
}
