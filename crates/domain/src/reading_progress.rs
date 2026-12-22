use serde::{Deserialize, Serialize};

use crate::{Content, ContentKey, CoreError, Result, SourceId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadingProgress {
    pub content: ContentKey,
    pub chapter_id: SourceId,
    pub page_index: u32,
    pub page_count: u32,
    /// Scroll position inside the page, from 0.0 (top) up to 1.0.
    pub page_offset: f32,
    pub updated_at_unix_ms: i64,
}

impl ReadingProgress {
    pub fn validate(&self) -> Result<()> {
        if self.page_index >= self.page_count {
            return Err(CoreError::InvalidInput(
                "page index outside the chapter".into(),
            ));
        }
        if !(0.0..=1.0).contains(&self.page_offset) {
            return Err(CoreError::InvalidInput("page offset outside 0..=1".into()));
        }
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.page_index + 1 >= self.page_count
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub content: Content,
    pub added_at_unix_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub content: ContentKey,
    pub chapter_id: SourceId,
    pub page_index: u32,
    pub created_at_unix_ms: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress(page_index: u32, page_offset: f32) -> ReadingProgress {
        ReadingProgress {
            content: ContentKey::new("demo", "a").unwrap(),
            chapter_id: SourceId::new("1").unwrap(),
            page_index,
            page_count: 3,
            page_offset,
            updated_at_unix_ms: 0,
        }
    }

    #[test]
    fn validates_bounds() {
        assert!(progress(2, 1.0).validate().is_ok());
        assert!(progress(3, 0.0).validate().is_err());
        assert!(progress(0, 1.5).validate().is_err());
        assert!(progress(0, f32::NAN).validate().is_err());
    }

    #[test]
    fn finished_on_last_page() {
        assert!(progress(2, 0.0).is_finished());
        assert!(!progress(1, 0.0).is_finished());
    }
}
