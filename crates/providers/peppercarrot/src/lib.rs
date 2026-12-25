//! Pepper&Carrot by David Revoy (<https://www.peppercarrot.com>), published
//! under CC BY 4.0, read through the project's documented public API:
//! <https://www.peppercarrot.com/en/documentation/130_API.html>.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use rustoon_domain::{
    Chapter, Content, ContentKey, ContentMeta, ContentType, CoreError, License, PageRef,
    PageSource, ProviderId, Result, SourceId,
};
use rustoon_network::{HttpClient, NetworkPolicy};
use rustoon_provider_api::{
    Capability, ContentCategory, PROVIDER_API_VERSION, Provider, ProviderManifest, SourceKind,
};
use serde::Deserialize;
use tokio::sync::Mutex;

pub const PROVIDER_ID: &str = "peppercarrot";
const BASE_URL: &str = "https://www.peppercarrot.com/0_sources";
const HOSTS: [&str; 2] = ["www.peppercarrot.com", "peppercarrot.com"];
/// Offered when no language is asked for. The project's codes are its own.
const LANGUAGES: [&str; 7] = ["en", "id", "fr", "es", "de", "ja", "pt"];
const INDEX_TTL: Duration = Duration::from_secs(30 * 60);
const MAX_INDEX_BYTES: u64 = 2 * 1024 * 1024;
const MAX_IMAGE_BYTES: u64 = 12 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct Episode {
    name: String,
    total_pages: u32,
    translated_languages: Vec<String>,
}

impl Episode {
    /// `ep07_The-Wish` is episode 7. Anything unexpected is skipped, so a name
    /// can never smuggle a path into an address.
    fn number(&self) -> Option<u32> {
        let safe = self
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        let number = self.name.strip_prefix("ep")?.split('_').next()?;
        (safe && self.total_pages <= 500).then(|| number.parse().ok())?
    }
}

fn language_ok(code: &str) -> bool {
    (2..=8).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

pub struct PepperCarrot {
    manifest: ProviderManifest,
    http: HttpClient,
    base_url: String,
    index: Mutex<Option<(Instant, Arc<Vec<Episode>>)>>,
}

impl PepperCarrot {
    pub fn new() -> Result<Self> {
        Self::with_policy(BASE_URL, NetworkPolicy::for_hosts(HOSTS))
    }

    /// For tests: point the adapter at another server under another policy.
    pub fn with_policy(base_url: &str, policy: NetworkPolicy) -> Result<Self> {
        let manifest = ProviderManifest {
            id: ProviderId::new(PROVIDER_ID)?,
            name: "Pepper&Carrot".into(),
            version: 1,
            api_version: PROVIDER_API_VERSION,
            kind: SourceKind::OfficialApi,
            categories: vec![ContentCategory::Webcomic],
            provenance_url: "https://www.peppercarrot.com/en/documentation/130_API.html".into(),
            languages: LANGUAGES.map(str::to_owned).to_vec(),
            capabilities: vec![
                Capability::Search,
                Capability::Details,
                Capability::Chapters,
                Capability::Pages,
            ],
            allowed_hosts: policy.allowed_hosts.clone(),
            permission: "CC BY 4.0".into(),
            permission_url: "https://www.peppercarrot.com/en/license/index.html".into(),
            attribution: "Pepper&Carrot by David Revoy, peppercarrot.com, CC BY 4.0".into(),
        };
        Ok(Self {
            manifest,
            http: HttpClient::new(policy)?,
            base_url: base_url.to_owned(),
            index: Mutex::new(None),
        })
    }

    async fn episodes(&self) -> Result<Arc<Vec<Episode>>> {
        let mut index = self.index.lock().await;
        if let Some((fetched, episodes)) = index.as_ref()
            && fetched.elapsed() < INDEX_TTL
        {
            return Ok(episodes.clone());
        }
        let episodes = Arc::new(self.fetch_episodes().await?);
        *index = Some((Instant::now(), episodes.clone()));
        Ok(episodes)
    }

    async fn fetch_episodes(&self) -> Result<Vec<Episode>> {
        let url = format!("{}/episodes.json", self.base_url);
        let body = self.http.get_bytes(&url, MAX_INDEX_BYTES).await?;
        serde_json::from_slice(&body).map_err(|_| {
            CoreError::ProviderUnavailable("the episode list has an unknown format".into())
        })
    }

    fn image_url(&self, episode: &Episode, language: &str, page: Option<u32>) -> Option<String> {
        let number = episode.number()?;
        let page = page.map(|p| format!("P{p:02}")).unwrap_or_default();
        Some(format!(
            "{}/{}/low-res/{language}_Pepper-and-Carrot_by-David-Revoy_E{number:02}{page}.jpg",
            self.base_url, episode.name
        ))
    }

    /// The series in one language, if at least one episode is translated.
    fn series(&self, episodes: &[Episode], language: &str) -> Result<Option<Content>> {
        let Some(first) = episodes
            .iter()
            .find(|e| e.number().is_some() && e.translated_languages.iter().any(|l| l == language))
        else {
            return Ok(None);
        };
        Ok(Some(Content {
            meta: ContentMeta {
                artists: vec!["David Revoy".into()],
                content_type: Some(ContentType::Webcomic),
                available_languages: LANGUAGES.map(str::to_owned).to_vec(),
                source_url: Some(format!("https://www.peppercarrot.com/{language}/")),
                ..ContentMeta::default()
            },
            key: ContentKey::new(PROVIDER_ID, language)?,
            title: format!("Pepper&Carrot ({language})"),
            authors: vec!["David Revoy".into()],
            description: Some(
                "An open webcomic about Pepper, a young witch, and her cat Carrot.".into(),
            ),
            cover: self
                .image_url(first, language, None)
                .map(|url| PageSource::Https { url }),
            language: Some(language.to_owned()),
            license: License {
                name: "CC-BY-4.0".into(),
                url: Some("https://creativecommons.org/licenses/by/4.0/".into()),
                attribution: Some(self.manifest.attribution.clone()),
                allows_offline: true,
            },
        }))
    }
}

#[async_trait]
impl Provider for PepperCarrot {
    fn manifest(&self) -> &ProviderManifest {
        &self.manifest
    }

    async fn health_check(&self) -> Result<()> {
        if self.fetch_episodes().await?.is_empty() {
            return Err(CoreError::ProviderUnavailable(
                "the episode list is empty".into(),
            ));
        }
        Ok(())
    }

    async fn search(&self, query: &str, language: Option<&str>) -> Result<Vec<Content>> {
        let query = query.trim().to_lowercase();
        let matches = ["pepper&carrot", "pepper and carrot", "david revoy"]
            .iter()
            .any(|name| name.contains(&query));
        if !matches {
            return Ok(Vec::new());
        }
        let episodes = self.episodes().await?;
        let languages = match language {
            Some(code) if language_ok(code) => vec![code],
            Some(_) => return Ok(Vec::new()),
            None => LANGUAGES.to_vec(),
        };
        languages
            .into_iter()
            .filter_map(|code| self.series(&episodes, code).transpose())
            .collect()
    }

    async fn details(&self, content_id: &SourceId) -> Result<Content> {
        if !language_ok(content_id.as_str()) {
            return Err(CoreError::NotFound);
        }
        let episodes = self.episodes().await?;
        self.series(&episodes, content_id.as_str())?
            .ok_or(CoreError::NotFound)
    }

    async fn chapters(&self, content_id: &SourceId) -> Result<Vec<Chapter>> {
        let key = self.details(content_id).await?.key;
        let episodes = self.episodes().await?;
        episodes
            .iter()
            .filter(|e| {
                e.translated_languages
                    .iter()
                    .any(|l| l == content_id.as_str())
            })
            .filter_map(|e| Some((e, e.number()?)))
            .map(|(episode, number)| {
                let title = episode
                    .name
                    .split_once('_')
                    .map_or_else(String::new, |(_, t)| t.replace('-', " "));
                Ok(Chapter {
                    content: key.clone(),
                    id: SourceId::new(episode.name.clone())?,
                    order: number,
                    title: format!("{number}. {title}"),
                    language: Some(content_id.as_str().to_owned()),
                })
            })
            .collect()
    }

    async fn pages(&self, content_id: &SourceId, chapter_id: &SourceId) -> Result<Vec<PageRef>> {
        if !language_ok(content_id.as_str()) {
            return Err(CoreError::NotFound);
        }
        let language = content_id.as_str();
        let episodes = self.episodes().await?;
        let episode = episodes
            .iter()
            .find(|e| {
                e.name == chapter_id.as_str()
                    && e.translated_languages.iter().any(|l| l == language)
            })
            .ok_or(CoreError::NotFound)?;
        // Page 0 is the title strip; the API numbers pages up to `total_pages`.
        (0..=episode.total_pages)
            .map(|page| {
                let url = self
                    .image_url(episode, language, Some(page))
                    .ok_or(CoreError::NotFound)?;
                Ok(PageRef {
                    index: page,
                    source: PageSource::Https { url },
                })
            })
            .collect()
    }

    async fn download(&self, url: &str, target: PathBuf) -> Result<()> {
        let first = self
            .http
            .download_image(url, target.clone(), MAX_IMAGE_BYTES)
            .await;
        // The API allows animated pages to be GIF instead of JPEG.
        match (first, url.strip_suffix(".jpg")) {
            (Err(CoreError::NotFound), Some(stem)) => {
                let gif = format!("{stem}.gif");
                self.http
                    .download_image(&gif, target, MAX_IMAGE_BYTES)
                    .await?;
            }
            (result, _) => {
                result?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    // Synthetic data in the shape the API documents.
    const INDEX: &str = r#"[
        {"name":"ep01_Potion-of-Flight","total_pages":2,"translated_languages":["en","fr","id"]},
        {"name":"ep02_Rainbow-potions","total_pages":3,"translated_languages":["en"]},
        {"name":"../evil","total_pages":1,"translated_languages":["en"]}
    ]"#;

    async fn setup() -> (MockServer, PepperCarrot) {
        let server = MockServer::start().await;
        Mock::given(path("/episodes.json"))
            .respond_with(ResponseTemplate::new(200).set_body_string(INDEX))
            .mount(&server)
            .await;
        let mut policy = NetworkPolicy::for_hosts(["127.0.0.1"]);
        policy.allow_http_loopback = true;
        policy.min_request_interval = Duration::ZERO;
        let provider = PepperCarrot::with_policy(&server.uri(), policy).unwrap();
        (server, provider)
    }

    fn id(value: &str) -> SourceId {
        SourceId::new(value).unwrap()
    }

    #[test]
    fn the_shipped_manifest_is_valid() {
        PepperCarrot::new().unwrap().manifest().validate().unwrap();
    }

    #[tokio::test]
    async fn lists_translated_episodes_and_builds_documented_addresses() {
        let (server, provider) = setup().await;
        let found = provider.search("", Some("id")).await.unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].key.content_id, id("id"));
        assert_eq!(provider.chapters(&id("en")).await.unwrap().len(), 2);
        assert_eq!(provider.chapters(&id("id")).await.unwrap().len(), 1);

        let pages = provider
            .pages(&id("en"), &id("ep02_Rainbow-potions"))
            .await
            .unwrap();
        assert_eq!(pages.len(), 4);
        assert_eq!(
            pages[3].source,
            PageSource::Https {
                url: format!(
                    "{}/ep02_Rainbow-potions/low-res/en_Pepper-and-Carrot_by-David-Revoy_E02P03.jpg",
                    server.uri()
                )
            }
        );
        // The index is fetched once and reused.
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn unknown_languages_and_queries_find_nothing() {
        let (_server, provider) = setup().await;
        assert!(provider.search("", Some("../x")).await.unwrap().is_empty());
        assert!(provider.search("naruto", None).await.unwrap().is_empty());
        assert_eq!(provider.details(&id("zz")).await, Err(CoreError::NotFound));
    }

    #[tokio::test]
    async fn falls_back_to_gif_pages() {
        let (server, provider) = setup().await;
        Mock::given(path("/a.gif"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(b"GIF89a".to_vec(), "image/gif"))
            .mount(&server)
            .await;
        let target = std::env::temp_dir().join(format!("rustoon-gif-{}", std::process::id()));
        provider
            .download(&format!("{}/a.jpg", server.uri()), target.clone())
            .await
            .unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"GIF89a");
        std::fs::remove_file(target).unwrap();
    }

    /// Talks to the real site. Run explicitly: `cargo test -- --ignored`.
    #[tokio::test]
    #[ignore = "needs the network"]
    async fn live_api_still_matches() {
        let provider = PepperCarrot::new().unwrap();
        let catalog = provider.search("", Some("en")).await.unwrap();
        assert_eq!(catalog.len(), 1);
        let details = provider.details(&id("en")).await.unwrap();
        assert_eq!(details.license.name, "CC-BY-4.0");
        let chapters = provider.chapters(&id("en")).await.unwrap();
        assert!(chapters.len() > 30, "found {}", chapters.len());

        // The first episode in English and Indonesian, page by page.
        let mut broken = Vec::new();
        for language in ["en", "id"] {
            let chapters = provider.chapters(&id(language)).await.unwrap();
            let pages = provider
                .pages(&id(language), &chapters[0].id)
                .await
                .unwrap();
            assert!(pages.len() > 2, "found {}", pages.len());
            for page in &pages {
                let PageSource::Https { url } = &page.source else {
                    panic!("expected an address");
                };
                broken.extend(check_image(&provider, url).await);
            }
        }
        // The catalog cover of every offered language.
        for content in provider.search("", None).await.unwrap() {
            let Some(PageSource::Https { url }) = &content.cover else {
                panic!("{} has no cover", content.title);
            };
            broken.extend(check_image(&provider, url).await);
        }
        assert!(broken.is_empty(), "{broken:#?}");
    }

    /// Downloads one picture and says what is wrong with it, if anything.
    async fn check_image(provider: &PepperCarrot, url: &str) -> Option<String> {
        let name = url.rsplit('/').next().unwrap();
        let target = std::env::temp_dir().join(format!("rustoon-live-{name}"));
        if let Err(error) = provider.download(url, target.clone()).await {
            return Some(format!("{url}: {error}"));
        }
        let bytes = std::fs::read(&target).unwrap();
        std::fs::remove_file(target).unwrap();
        println!("{} bytes from {url}", bytes.len());
        let image = bytes.starts_with(&[0xFF, 0xD8, 0xFF]) || bytes.starts_with(b"GIF8");
        (!image || bytes.len() < 1_000).then(|| format!("{url}: not a usable image"))
    }
}
