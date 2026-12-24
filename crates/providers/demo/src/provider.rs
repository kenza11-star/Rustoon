use async_trait::async_trait;
use rustoon_domain::{Chapter, Content, CoreError, PageRef, ProviderId, Result, SourceId};
use rustoon_provider_api::{
    Capability, ContentCategory, PROVIDER_API_VERSION, Provider, ProviderManifest, SourceKind,
};

/// The offline sample provider behind the common provider contract.
pub struct DemoProvider(ProviderManifest);

impl DemoProvider {
    pub fn new() -> Self {
        Self(ProviderManifest {
            id: ProviderId::new(crate::PROVIDER_ID).expect("demo identifiers are valid"),
            name: "Rustoon samples".into(),
            version: 1,
            api_version: PROVIDER_API_VERSION,
            kind: SourceKind::Bundled,
            categories: vec![ContentCategory::Sample],
            provenance_url: "https://github.com/kenza11-star/Rustoon".into(),
            languages: vec!["en".into(), "id".into()],
            capabilities: vec![
                Capability::Search,
                Capability::Details,
                Capability::Chapters,
                Capability::Pages,
            ],
            allowed_hosts: vec![],
            permission: "CC0-1.0, written for this app".into(),
            permission_url: "https://creativecommons.org/publicdomain/zero/1.0/".into(),
            attribution: "Rustoon sample content".into(),
        })
    }
}

impl Default for DemoProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Provider for DemoProvider {
    fn manifest(&self) -> &ProviderManifest {
        &self.0
    }

    async fn health_check(&self) -> Result<()> {
        // Everything is built into the app.
        Ok(())
    }

    async fn search(&self, query: &str, language: Option<&str>) -> Result<Vec<Content>> {
        Ok(crate::search(query, language))
    }

    async fn details(&self, content_id: &SourceId) -> Result<Content> {
        crate::catalog()
            .into_iter()
            .find(|c| &c.key.content_id == content_id)
            .ok_or(CoreError::NotFound)
    }

    async fn chapters(&self, content_id: &SourceId) -> Result<Vec<Chapter>> {
        let key = self.details(content_id).await?.key;
        Ok(crate::chapters(&key))
    }

    async fn pages(&self, content_id: &SourceId, chapter_id: &SourceId) -> Result<Vec<PageRef>> {
        let key = self.details(content_id).await?.key;
        crate::pages(&key, chapter_id)
    }

    fn render(&self, seed: &str) -> Result<Vec<u8>> {
        crate::render(seed)
    }
}
