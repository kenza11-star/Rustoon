use serde::{Deserialize, Serialize};

use crate::{ContentKey, SourceId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub content: ContentKey,
    pub id: SourceId,
    /// Position in reading order; lower numbers are read first.
    pub order: u32,
    pub title: String,
    pub language: Option<String>,
}
