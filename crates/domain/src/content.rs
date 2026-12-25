use serde::{Deserialize, Serialize};

use crate::{ContentKey, ContentMeta, PageSource};

/// Permission under which a provider offers a title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct License {
    /// Short name such as `CC0-1.0` or `CC-BY-4.0`.
    pub name: String,
    pub url: Option<String>,
    pub attribution: Option<String>,
    /// Whether the source allows keeping a copy for offline reading.
    pub allows_offline: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    pub key: ContentKey,
    pub title: String,
    pub authors: Vec<String>,
    pub description: Option<String>,
    pub cover: Option<PageSource>,
    pub language: Option<String>,
    pub license: License,
    #[serde(default)]
    pub meta: ContentMeta,
}
