use std::sync::Arc;

use rustoon_domain::{ContentKey, CoreError, LibraryEntry, Result};

use crate::{ContentStore, LibraryStore, unix_ms_now};

pub struct LibraryService<S> {
    store: Arc<S>,
}

impl<S: ContentStore + LibraryStore> LibraryService<S> {
    pub fn new(store: Arc<S>) -> Self {
        Self { store }
    }

    /// Only titles whose details are already stored can be added.
    pub fn add(&self, key: &ContentKey) -> Result<()> {
        if self.store.content(key)?.is_none() {
            return Err(CoreError::NotFound);
        }
        self.store.add_to_library(key, unix_ms_now())
    }

    pub fn remove(&self, key: &ContentKey) -> Result<()> {
        self.store.remove_from_library(key)
    }

    pub fn contains(&self, key: &ContentKey) -> Result<bool> {
        self.store.in_library(key)
    }

    pub fn entries(&self) -> Result<Vec<LibraryEntry>> {
        self.store.library()
    }
}
