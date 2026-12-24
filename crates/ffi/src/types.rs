//! DTOs crossing the FFI boundary and their conversions.

use rustoon_core as core;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ApiError {
    #[error("not found")]
    NotFound,
    #[error("invalid input: {reason}")]
    InvalidInput { reason: String },
    #[error("storage error: {reason}")]
    Storage { reason: String },
    #[error("network error: {reason}")]
    Network { reason: String },
    #[error("provider unavailable: {reason}")]
    ProviderUnavailable { reason: String },
    #[error("not permitted: {reason}")]
    NotPermitted { reason: String },
}

impl From<core::CoreError> for ApiError {
    fn from(error: core::CoreError) -> Self {
        use core::CoreError as E;
        match error {
            E::NotFound => Self::NotFound,
            E::InvalidInput(reason) => Self::InvalidInput { reason },
            E::Storage(reason) => Self::Storage { reason },
            E::Network(reason) => Self::Network { reason },
            E::ProviderUnavailable(reason) => Self::ProviderUnavailable { reason },
            E::NotPermitted(reason) => Self::NotPermitted { reason },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ContentRef {
    pub provider_id: String,
    pub content_id: String,
}

impl ContentRef {
    pub(crate) fn key(&self) -> Result<core::ContentKey, ApiError> {
        Ok(core::ContentKey::new(
            self.provider_id.clone(),
            self.content_id.clone(),
        )?)
    }
}

impl From<&core::ContentKey> for ContentRef {
    fn from(key: &core::ContentKey) -> Self {
        Self {
            provider_id: key.provider_id.as_str().to_owned(),
            content_id: key.content_id.as_str().to_owned(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ContentInfo {
    pub reference: ContentRef,
    pub title: String,
    pub authors: Vec<String>,
    pub description: Option<String>,
    pub language: Option<String>,
    pub license_name: String,
    pub attribution: Option<String>,
    pub allows_offline: bool,
}

impl From<core::Content> for ContentInfo {
    fn from(c: core::Content) -> Self {
        Self {
            reference: (&c.key).into(),
            title: c.title,
            authors: c.authors,
            description: c.description,
            language: c.language,
            license_name: c.license.name,
            attribution: c.license.attribution,
            allows_offline: c.license.allows_offline,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ChapterInfo {
    pub id: String,
    pub title: String,
}

impl From<core::Chapter> for ChapterInfo {
    fn from(c: core::Chapter) -> Self {
        Self {
            id: c.id.into(),
            title: c.title,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Progress {
    pub content: ContentRef,
    pub chapter_id: String,
    pub page_index: u32,
    pub page_count: u32,
    pub page_offset: f32,
    pub updated_at_unix_ms: i64,
}

impl From<core::ReadingProgress> for Progress {
    fn from(p: core::ReadingProgress) -> Self {
        Self {
            content: (&p.content).into(),
            chapter_id: p.chapter_id.into(),
            page_index: p.page_index,
            page_count: p.page_count,
            page_offset: p.page_offset,
            updated_at_unix_ms: p.updated_at_unix_ms,
        }
    }
}

/// Declares an FFI mirror of a domain enum, with conversions both ways.
macro_rules! mirrored_enum {
    ($name:ident { $($variant:ident),+ }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
        pub enum $name {
            $($variant),+
        }

        impl From<core::$name> for $name {
            fn from(value: core::$name) -> Self {
                match value {
                    $(core::$name::$variant => Self::$variant),+
                }
            }
        }

        impl From<$name> for core::$name {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => Self::$variant),+
                }
            }
        }
    };
}

mirrored_enum!(ReadingMode {
    Vertical,
    Horizontal
});
mirrored_enum!(ReadingDirection {
    LeftToRight,
    RightToLeft
});
mirrored_enum!(FitMode {
    Width,
    Height,
    Screen
});
mirrored_enum!(Background { Black, Gray, White });

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ReaderSettings {
    pub mode: ReadingMode,
    pub direction: ReadingDirection,
    pub fit: FitMode,
    pub background: Background,
    pub keep_screen_on: bool,
}

impl From<core::ReaderSettings> for ReaderSettings {
    fn from(s: core::ReaderSettings) -> Self {
        Self {
            mode: s.mode.into(),
            direction: s.direction.into(),
            fit: s.fit.into(),
            background: s.background.into(),
            keep_screen_on: s.keep_screen_on,
        }
    }
}

impl From<ReaderSettings> for core::ReaderSettings {
    fn from(s: ReaderSettings) -> Self {
        Self {
            mode: s.mode.into(),
            direction: s.direction.into(),
            fit: s.fit.into(),
            background: s.background.into(),
            keep_screen_on: s.keep_screen_on,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SourceKind {
    OfficialApi,
    Licensed,
    PublicDomain,
    Authorized,
    Bundled,
}

impl From<core::SourceKind> for SourceKind {
    fn from(kind: core::SourceKind) -> Self {
        match kind {
            core::SourceKind::OfficialApi => Self::OfficialApi,
            core::SourceKind::Licensed => Self::Licensed,
            core::SourceKind::PublicDomain => Self::PublicDomain,
            core::SourceKind::Authorized => Self::Authorized,
            core::SourceKind::Bundled => Self::Bundled,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ContentCategory {
    Manga,
    Webtoon,
    Webcomic,
    ComicStrip,
    Sample,
}

impl From<core::ContentCategory> for ContentCategory {
    fn from(category: core::ContentCategory) -> Self {
        match category {
            core::ContentCategory::Manga => Self::Manga,
            core::ContentCategory::Webtoon => Self::Webtoon,
            core::ContentCategory::Webcomic => Self::Webcomic,
            core::ContentCategory::ComicStrip => Self::ComicStrip,
            core::ContentCategory::Sample => Self::Sample,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SourceFeature {
    Search,
    Details,
    Chapters,
    Pages,
}

impl From<core::Capability> for SourceFeature {
    fn from(capability: core::Capability) -> Self {
        match capability {
            core::Capability::Search => Self::Search,
            core::Capability::Details => Self::Details,
            core::Capability::Chapters => Self::Chapters,
            core::Capability::Pages => Self::Pages,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum SourceHealth {
    Unknown,
    Healthy,
    Failing { message: String },
}

impl From<core::Health> for SourceHealth {
    fn from(health: core::Health) -> Self {
        match health {
            core::Health::Unknown => Self::Unknown,
            core::Health::Healthy => Self::Healthy,
            core::Health::Failing(error) => Self::Failing {
                message: error.to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub version: u32,
    pub api_version: u32,
    pub kind: SourceKind,
    pub categories: Vec<ContentCategory>,
    pub languages: Vec<String>,
    pub features: Vec<SourceFeature>,
    pub provenance_url: String,
    pub permission: String,
    pub permission_url: String,
    pub attribution: String,
    pub enabled: bool,
    pub compatible: bool,
    pub health: SourceHealth,
}

impl From<core::ProviderInfo> for ProviderInfo {
    fn from(p: core::ProviderInfo) -> Self {
        Self {
            id: p.id.into(),
            name: p.name,
            version: p.version,
            api_version: p.api_version,
            kind: p.kind.into(),
            categories: p.categories.into_iter().map(Into::into).collect(),
            languages: p.languages,
            features: p.features.into_iter().map(Into::into).collect(),
            provenance_url: p.provenance_url,
            permission: p.permission,
            permission_url: p.permission_url,
            attribution: p.attribution,
            enabled: p.enabled,
            compatible: p.compatible,
            health: p.health.into(),
        }
    }
}

/// An official site the app links to and reads nothing from.
#[derive(Debug, Clone, uniffi::Record)]
pub struct LinkedSource {
    pub id: String,
    pub name: String,
    pub url: String,
    pub languages: Vec<String>,
    pub categories: Vec<ContentCategory>,
}

impl From<&core::LinkedSource> for LinkedSource {
    fn from(s: &core::LinkedSource) -> Self {
        Self {
            id: s.id.to_owned(),
            name: s.name.to_owned(),
            url: s.url.to_owned(),
            languages: s.languages.iter().map(|l| (*l).to_owned()).collect(),
            categories: s.categories.iter().copied().map(Into::into).collect(),
        }
    }
}

/// A provider that could not answer.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ProviderFailure {
    pub provider_id: String,
    pub provider_name: String,
    pub message: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BrowseResult {
    pub items: Vec<ContentInfo>,
    pub failures: Vec<ProviderFailure>,
}

impl From<core::SearchOutcome> for BrowseResult {
    fn from(outcome: core::SearchOutcome) -> Self {
        Self {
            items: outcome.results.into_iter().map(Into::into).collect(),
            failures: outcome
                .failures
                .into_iter()
                .map(|f| ProviderFailure {
                    provider_id: f.provider_id.into(),
                    provider_name: f.provider_name,
                    message: f.error.to_string(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct HistoryEntry {
    pub content: ContentInfo,
    pub chapter_title: String,
    pub progress: Progress,
}

impl From<core::HistoryItem> for HistoryEntry {
    fn from(item: core::HistoryItem) -> Self {
        Self {
            content: item.content.into(),
            chapter_title: item.chapter_title,
            progress: item.progress.into(),
        }
    }
}

/// What a restored backup contained.
#[derive(Debug, Clone, uniffi::Record)]
pub struct RestoreSummary {
    pub titles: u32,
    pub progress: u32,
    pub bookmarks: u32,
}

impl From<core::RestoreSummary> for RestoreSummary {
    fn from(s: core::RestoreSummary) -> Self {
        Self {
            titles: s.titles,
            progress: s.progress,
            bookmarks: s.bookmarks,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct DownloadStatus {
    pub chapter_id: String,
    pub completed: u32,
    pub total: u32,
}

impl From<core::DownloadJob> for DownloadStatus {
    fn from(job: core::DownloadJob) -> Self {
        Self {
            chapter_id: job.chapter_id.into(),
            completed: job.completed,
            total: job.total,
        }
    }
}
