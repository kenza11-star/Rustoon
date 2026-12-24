/// Operations a provider declares. Undeclared operations are never called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Search,
    Details,
    Chapters,
    Pages,
}

/// Kind of content a source carries, for filtering in the source manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentCategory {
    Manga,
    Webtoon,
    Webcomic,
    ComicStrip,
    Sample,
}

/// The ground on which a source may be read inside the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    /// A documented public API under a license that permits reuse.
    OfficialApi,
    /// Content licensed to this app.
    Licensed,
    /// Works no longer under copyright.
    PublicDomain,
    /// Written permission from the rights holder.
    Authorized,
    /// Sample content that ships with the app.
    Bundled,
}
