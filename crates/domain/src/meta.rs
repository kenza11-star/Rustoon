use serde::{Deserialize, Serialize};

/// What kind of comic a title is, as its source reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ContentType {
    Manga,
    Manhwa,
    Manhua,
    Webtoon,
    Webcomic,
    ComicStrip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PublicationStatus {
    Ongoing,
    Completed,
    Hiatus,
}

/// Where the reader stands with a title in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ReadingStatus {
    #[default]
    Reading,
    Completed,
    PlanToRead,
    OnHold,
    Dropped,
}

/// Details a source may or may not provide. Nothing here is ever guessed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ContentMeta {
    pub alternative_titles: Vec<String>,
    pub artists: Vec<String>,
    pub genres: Vec<String>,
    pub content_type: Option<ContentType>,
    pub status: Option<PublicationStatus>,
    pub available_languages: Vec<String>,
    /// The title's page on the source's own website.
    pub source_url: Option<String>,
}
