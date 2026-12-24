use std::path::PathBuf;

use async_trait::async_trait;
use rustoon_domain::{Chapter, Content, CoreError, PageRef, Result, SourceId};

use crate::ProviderManifest;

#[async_trait]
pub trait Provider: Send + Sync {
    fn manifest(&self) -> &ProviderManifest;

    /// Asks the source itself, not a cache, whether it can be read right now.
    async fn health_check(&self) -> Result<()>;

    /// An empty query lists the catalog.
    async fn search(&self, query: &str, language: Option<&str>) -> Result<Vec<Content>>;

    async fn details(&self, content_id: &SourceId) -> Result<Content>;

    async fn chapters(&self, content_id: &SourceId) -> Result<Vec<Chapter>>;

    async fn pages(&self, content_id: &SourceId, chapter_id: &SourceId) -> Result<Vec<PageRef>>;

    /// Draws a `Generated` page source.
    fn render(&self, _seed: &str) -> Result<Vec<u8>> {
        Err(CoreError::NotPermitted(
            "provider does not draw pages".into(),
        ))
    }

    /// Streams an `Https` page source into `target` under this provider's
    /// network policy.
    async fn download(&self, _url: &str, _target: PathBuf) -> Result<()> {
        Err(CoreError::NotPermitted(
            "provider has no network access".into(),
        ))
    }
}
