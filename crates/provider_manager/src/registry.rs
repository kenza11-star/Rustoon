use std::collections::HashMap;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures::FutureExt;
use futures::future::join_all;
use rustoon_domain::{Chapter, Content, CoreError, PageRef, ProviderId, Result, SourceId};
use rustoon_provider_api::{Capability, Provider, ProviderManifest};

use crate::validation;

/// One provider that could not answer a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchFailure {
    pub provider_id: ProviderId,
    pub provider_name: String,
    pub error: CoreError,
}

/// What is known about a provider from the calls made since the app started.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Health {
    #[default]
    Unknown,
    Healthy,
    Failing(CoreError),
}

#[derive(Debug, Default)]
pub struct SearchOutcome {
    pub results: Vec<Content>,
    pub failures: Vec<SearchFailure>,
}

pub struct ProviderManager {
    providers: Vec<Arc<dyn Provider>>,
    timeout: Duration,
    health: Mutex<HashMap<ProviderId, Health>>,
}

impl ProviderManager {
    pub fn new(timeout: Duration) -> Self {
        Self {
            providers: Vec::new(),
            timeout,
            health: Mutex::default(),
        }
    }

    pub fn register(&mut self, provider: Arc<dyn Provider>) -> Result<()> {
        provider.manifest().validate()?;
        if self.get(&provider.manifest().id).is_some() {
            return Err(CoreError::InvalidInput("provider registered twice".into()));
        }
        self.providers.push(provider);
        Ok(())
    }

    pub fn manifests(&self) -> impl Iterator<Item = &ProviderManifest> {
        self.providers.iter().map(|p| p.manifest())
    }

    pub fn get(&self, id: &ProviderId) -> Option<&Arc<dyn Provider>> {
        self.providers.iter().find(|p| &p.manifest().id == id)
    }

    fn require(&self, id: &ProviderId, capability: Capability) -> Result<&Arc<dyn Provider>> {
        let provider = self
            .get(id)
            .ok_or_else(|| CoreError::ProviderUnavailable("provider is not installed".into()))?;
        if provider.manifest().supports(capability) {
            Ok(provider)
        } else {
            Err(CoreError::NotPermitted(
                "operation not declared by the provider".into(),
            ))
        }
    }

    pub fn health(&self, id: &ProviderId) -> Health {
        self.health_map().get(id).cloned().unwrap_or_default()
    }

    fn health_map(&self) -> MutexGuard<'_, HashMap<ProviderId, Health>> {
        // The map stays consistent even if a holder panicked.
        self.health.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Remembers how a call went. A missing title says nothing about the source.
    fn record<T>(&self, id: &ProviderId, result: Result<T>) -> Result<T> {
        match &result {
            Ok(_) => {
                self.health_map().insert(id.clone(), Health::Healthy);
            }
            Err(error @ (CoreError::Network(_) | CoreError::ProviderUnavailable(_))) => {
                self.health_map()
                    .insert(id.clone(), Health::Failing(error.clone()));
            }
            Err(_) => {}
        }
        result
    }

    /// Contacts one source and remembers the answer.
    pub async fn check_health(&self, id: &ProviderId) -> Result<Health> {
        let provider = self
            .get(id)
            .ok_or_else(|| CoreError::ProviderUnavailable("provider is not installed".into()))?;
        let result = self.guard(provider.health_check()).await;
        let _ = self.record(id, result);
        Ok(self.health(id))
    }

    /// Runs one provider operation with a deadline and a panic barrier.
    async fn guard<T>(&self, work: impl Future<Output = Result<T>> + Send) -> Result<T> {
        match tokio::time::timeout(self.timeout, AssertUnwindSafe(work).catch_unwind()).await {
            Ok(Ok(result)) => result,
            Ok(Err(_panic)) => Err(CoreError::ProviderUnavailable("provider crashed".into())),
            Err(_) => Err(CoreError::ProviderUnavailable("provider timed out".into())),
        }
    }

    /// Asks every listed provider at once. Failures are reported beside results.
    pub async fn search(
        &self,
        ids: &[ProviderId],
        query: &str,
        language: Option<&str>,
    ) -> SearchOutcome {
        let calls = ids.iter().filter_map(|id| {
            let provider = self.require(id, Capability::Search).ok()?;
            Some(async move {
                let found = self.guard(provider.search(query, language)).await;
                let found = found.and_then(|list| {
                    for item in &list {
                        validation::content(provider.manifest(), item)?;
                    }
                    Ok(list)
                });
                (provider, self.record(&provider.manifest().id, found))
            })
        });
        let mut outcome = SearchOutcome::default();
        for (provider, found) in join_all(calls).await {
            match found {
                Ok(list) => outcome.results.extend(list),
                Err(error) => outcome.failures.push(SearchFailure {
                    provider_id: provider.manifest().id.clone(),
                    provider_name: provider.manifest().name.clone(),
                    error,
                }),
            }
        }
        outcome
    }

    pub async fn details(&self, id: &ProviderId, content: &SourceId) -> Result<Content> {
        let provider = self.require(id, Capability::Details)?;
        let found = self.guard(provider.details(content)).await;
        let found = found.and_then(|found| {
            validation::content(provider.manifest(), &found)?;
            if &found.key.content_id != content {
                return Err(CoreError::ProviderUnavailable(
                    "provider returned another title".into(),
                ));
            }
            Ok(found)
        });
        self.record(id, found)
    }

    pub async fn chapters(&self, id: &ProviderId, content: &SourceId) -> Result<Vec<Chapter>> {
        let provider = self.require(id, Capability::Chapters)?;
        let list = self.guard(provider.chapters(content)).await;
        let list = list.and_then(|list| {
            validation::chapters(provider.manifest(), content, &list)?;
            Ok(list)
        });
        self.record(id, list)
    }

    pub async fn pages(
        &self,
        id: &ProviderId,
        content: &SourceId,
        chapter: &SourceId,
    ) -> Result<Vec<PageRef>> {
        let provider = self.require(id, Capability::Pages)?;
        let list = self.guard(provider.pages(content, chapter)).await;
        let list = list.and_then(|list| {
            validation::pages(provider.manifest(), &list)?;
            Ok(list)
        });
        self.record(id, list)
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use rustoon_domain::{ContentKey, License};
    use rustoon_provider_api::{ContentCategory, PROVIDER_API_VERSION, SourceKind};

    use super::*;

    enum Behaviour {
        Works,
        Fails,
        Panics,
        Hangs,
        Impersonates,
    }

    struct Fake(ProviderManifest, Behaviour);

    fn fake(id: &str, behaviour: Behaviour) -> Arc<Fake> {
        Arc::new(Fake(
            ProviderManifest {
                id: ProviderId::new(id).unwrap(),
                name: id.into(),
                version: 1,
                api_version: PROVIDER_API_VERSION,
                kind: SourceKind::Authorized,
                categories: vec![ContentCategory::Sample],
                provenance_url: "https://example.org".into(),
                languages: vec!["en".into()],
                capabilities: vec![Capability::Search],
                allowed_hosts: vec![],
                permission: "test".into(),
                permission_url: "https://example.org".into(),
                attribution: "test".into(),
            },
            behaviour,
        ))
    }

    #[async_trait]
    impl Provider for Fake {
        fn manifest(&self) -> &ProviderManifest {
            &self.0
        }
        async fn health_check(&self) -> Result<()> {
            match self.1 {
                Behaviour::Works => Ok(()),
                Behaviour::Panics => panic!("bug in provider"),
                _ => Err(CoreError::Network("down".into())),
            }
        }
        async fn search(&self, _: &str, _: Option<&str>) -> Result<Vec<Content>> {
            let owner = match self.1 {
                Behaviour::Works => self.0.id.as_str(),
                Behaviour::Impersonates => "someone-else",
                Behaviour::Fails => return Err(CoreError::Network("down".into())),
                Behaviour::Panics => panic!("bug in provider"),
                Behaviour::Hangs => std::future::pending().await,
            };
            Ok(vec![Content {
                meta: Default::default(),
                key: ContentKey::new(owner, "t")?,
                title: "t".into(),
                authors: vec![],
                description: None,
                cover: None,
                language: None,
                license: License {
                    name: "CC0".into(),
                    url: None,
                    attribution: None,
                    allows_offline: true,
                },
            }])
        }
        async fn details(&self, _: &SourceId) -> Result<Content> {
            Err(CoreError::NotFound)
        }
        async fn chapters(&self, _: &SourceId) -> Result<Vec<Chapter>> {
            Err(CoreError::NotFound)
        }
        async fn pages(&self, _: &SourceId, _: &SourceId) -> Result<Vec<PageRef>> {
            Err(CoreError::NotFound)
        }
    }

    #[tokio::test]
    async fn one_bad_provider_does_not_affect_the_others() {
        let mut manager = ProviderManager::new(Duration::from_millis(100));
        for (id, behaviour) in [
            ("good", Behaviour::Works),
            ("error", Behaviour::Fails),
            ("panic", Behaviour::Panics),
            ("hang", Behaviour::Hangs),
            ("liar", Behaviour::Impersonates),
        ] {
            manager.register(fake(id, behaviour)).unwrap();
        }
        let ids: Vec<_> = manager.manifests().map(|m| m.id.clone()).collect();
        let outcome = manager.search(&ids, "", None).await;
        assert_eq!(outcome.results.len(), 1);
        assert_eq!(outcome.results[0].key.provider_id.as_str(), "good");
        assert_eq!(outcome.failures.len(), 4);
    }

    #[tokio::test]
    async fn undeclared_operations_are_refused() {
        let mut manager = ProviderManager::new(Duration::from_secs(1));
        manager.register(fake("good", Behaviour::Works)).unwrap();
        let id = ProviderId::new("good").unwrap();
        let result = manager.chapters(&id, &SourceId::new("t").unwrap()).await;
        assert!(matches!(result, Err(CoreError::NotPermitted(_))));
    }

    #[test]
    fn manifests_without_permission_are_refused() {
        let mut manager = ProviderManager::new(Duration::from_secs(1));
        let mut bad = fake("bad", Behaviour::Works);
        Arc::get_mut(&mut bad).unwrap().0.permission.clear();
        assert!(manager.register(bad).is_err());
        manager.register(fake("a", Behaviour::Works)).unwrap();
        assert!(manager.register(fake("a", Behaviour::Works)).is_err());
    }

    #[tokio::test]
    async fn health_follows_what_the_source_answers() {
        let mut manager = ProviderManager::new(Duration::from_millis(100));
        for (id, behaviour) in [
            ("good", Behaviour::Works),
            ("down", Behaviour::Fails),
            ("panic", Behaviour::Panics),
        ] {
            manager.register(fake(id, behaviour)).unwrap();
        }
        let id = |name: &str| ProviderId::new(name).unwrap();
        assert_eq!(manager.health(&id("good")), Health::Unknown);
        assert_eq!(
            manager.check_health(&id("good")).await.unwrap(),
            Health::Healthy
        );
        for name in ["down", "panic"] {
            let health = manager.check_health(&id(name)).await.unwrap();
            assert!(matches!(health, Health::Failing(_)), "{name}");
        }
        // A failed search is reported the same way.
        manager.search(&[id("down")], "", None).await;
        assert!(matches!(manager.health(&id("down")), Health::Failing(_)));
    }

    #[test]
    fn providers_built_for_another_api_are_refused() {
        let mut manager = ProviderManager::new(Duration::from_secs(1));
        let mut old = fake("old", Behaviour::Works);
        Arc::get_mut(&mut old).unwrap().0.api_version = PROVIDER_API_VERSION + 1;
        let error = manager.register(old).unwrap_err();
        assert!(matches!(error, CoreError::ProviderUnavailable(_)));
        assert_eq!(manager.manifests().count(), 0);
    }
}
