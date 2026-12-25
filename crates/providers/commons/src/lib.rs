//! Public-domain comics from Wikimedia Commons, read through the documented
//! MediaWiki API: <https://www.mediawiki.org/wiki/API:Imageinfo>.
//!
//! The works are a fixed list chosen for the app. A file is only shown while
//! Commons itself marks it as public domain.

use std::collections::HashMap;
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

pub const PROVIDER_ID: &str = "commons";
const API_URL: &str = "https://commons.wikimedia.org/w/api.php";
/// The API, the originals and the thumbnails each have their own host.
const HOSTS: [&str; 3] = [
    "commons.wikimedia.org",
    "upload.wikimedia.org",
    "thumb.wikimedia.org",
];
/// One of the thumbnail widths Wikimedia serves.
const WIDTH: u32 = 1280;
const TTL: Duration = Duration::from_secs(30 * 60);
const MAX_JSON_BYTES: u64 = 1024 * 1024;
const MAX_IMAGE_BYTES: u64 = 12 * 1024 * 1024;

struct Work {
    id: &'static str,
    title: &'static str,
    author: &'static str,
    description: &'static str,
    chapters: &'static [Issue],
}

struct Issue {
    id: &'static str,
    title: &'static str,
    /// Commons file names without the `File:` prefix, in reading order.
    files: &'static [&'static str],
}

const WORKS: [Work; 1] = [Work {
    id: "little-nemo-1905",
    title: "Little Nemo in Slumberland (1905)",
    author: "Winsor McCay",
    description: "A boy's dreams, first printed in the New York Herald in 1905.",
    chapters: &[
        Issue {
            id: "1905-10",
            title: "October 1905",
            files: &["Little Nemo 1905-10-15.jpg"],
        },
        Issue {
            id: "1905-11",
            title: "November 1905",
            files: &["Little Nemo 1905-11-12.jpg", "Little Nemo 1905-11-26.jpg"],
        },
        Issue {
            id: "1905-12",
            title: "December 1905",
            files: &["Little Nemo 1905-12-24.jpg", "Little Nemo 1905-12-31.jpg"],
        },
    ],
}];

#[derive(Deserialize)]
struct Response {
    query: Query,
}

#[derive(Deserialize)]
struct Query {
    pages: Vec<FilePage>,
}

#[derive(Deserialize)]
struct FilePage {
    title: String,
    #[serde(default)]
    imageinfo: Vec<ImageInfo>,
}

#[derive(Deserialize)]
struct ImageInfo {
    thumburl: Option<String>,
    #[serde(default)]
    extmetadata: Metadata,
}

#[derive(Deserialize, Default)]
struct Metadata {
    #[serde(rename = "LicenseShortName")]
    license: Option<Value>,
}

#[derive(Deserialize)]
struct Value {
    value: String,
}

/// File name to picture address, only for files that are public domain.
type Files = Arc<HashMap<String, String>>;

pub struct Commons {
    manifest: ProviderManifest,
    http: HttpClient,
    api_url: String,
    policy: NetworkPolicy,
    files: Mutex<Option<(Instant, Files)>>,
}

fn all_files() -> impl Iterator<Item = &'static str> {
    WORKS
        .iter()
        .flat_map(|w| w.chapters)
        .flat_map(|c| c.files.iter().copied())
}

fn work(id: &SourceId) -> Result<&'static Work> {
    WORKS
        .iter()
        .find(|w| w.id == id.as_str())
        .ok_or(CoreError::NotFound)
}

impl Commons {
    pub fn new() -> Result<Self> {
        Self::with_policy(API_URL, NetworkPolicy::for_hosts(HOSTS))
    }

    /// For tests: point the adapter at another server under another policy.
    pub fn with_policy(api_url: &str, policy: NetworkPolicy) -> Result<Self> {
        let manifest = ProviderManifest {
            id: ProviderId::new(PROVIDER_ID)?,
            name: "Wikimedia Commons".into(),
            version: 1,
            api_version: PROVIDER_API_VERSION,
            kind: SourceKind::PublicDomain,
            categories: vec![ContentCategory::ComicStrip],
            provenance_url: "https://www.mediawiki.org/wiki/API:Imageinfo".into(),
            languages: vec!["en".into()],
            capabilities: vec![
                Capability::Search,
                Capability::Details,
                Capability::Chapters,
                Capability::Pages,
            ],
            allowed_hosts: policy.allowed_hosts.clone(),
            permission: "Public domain, checked for every file".into(),
            permission_url:
                "https://commons.wikimedia.org/wiki/Commons:Reusing_content_outside_Wikimedia"
                    .into(),
            attribution: "Public domain scans from Wikimedia Commons".into(),
        };
        Ok(Self {
            manifest,
            http: HttpClient::new(policy.clone())?,
            policy,
            api_url: api_url.to_owned(),
            files: Mutex::new(None),
        })
    }

    async fn fetch(&self) -> Result<Files> {
        let titles = all_files()
            .map(|name| format!("File:{}", name.replace(' ', "_")))
            .collect::<Vec<_>>()
            .join("%7C");
        let url = format!(
            "{}?action=query&format=json&formatversion=2&prop=imageinfo\
             &iiprop=url%7Cextmetadata&iiextmetadatafilter=LicenseShortName\
             &iiurlwidth={WIDTH}&titles={titles}",
            self.api_url
        );
        let body = self.http.get_bytes(&url, MAX_JSON_BYTES).await?;
        let response: Response = serde_json::from_slice(&body).map_err(|_| {
            CoreError::ProviderUnavailable("the file list has an unknown format".into())
        })?;
        let files = response
            .query
            .pages
            .into_iter()
            .filter_map(|page| {
                let info = page.imageinfo.into_iter().next()?;
                let public = info
                    .extmetadata
                    .license
                    .is_some_and(|l| l.value.eq_ignore_ascii_case("public domain"));
                let name = page.title.strip_prefix("File:")?.replace('_', " ");
                public.then_some((name, info.thumburl?))
            })
            .collect();
        Ok(Arc::new(files))
    }

    async fn files(&self) -> Result<Files> {
        let mut cached = self.files.lock().await;
        if let Some((fetched, files)) = cached.as_ref()
            && fetched.elapsed() < TTL
        {
            return Ok(files.clone());
        }
        let files = self.fetch().await?;
        *cached = Some((Instant::now(), files.clone()));
        Ok(files)
    }

    /// The work as shown in the app. Fails when none of it may be shown.
    fn content(&self, work: &Work, files: &HashMap<String, String>) -> Result<Content> {
        let cover = work
            .chapters
            .iter()
            .flat_map(|c| c.files)
            .find_map(|name| files.get(*name))
            .ok_or_else(|| CoreError::NotPermitted("no file is marked as public domain".into()))?;
        Ok(Content {
            meta: ContentMeta {
                artists: vec![work.author.into()],
                content_type: Some(ContentType::ComicStrip),
                available_languages: vec!["en".into()],
                source_url: Some(format!(
                    "https://commons.wikimedia.org/wiki/File:{}",
                    work.chapters[0].files[0].replace(' ', "_")
                )),
                ..ContentMeta::default()
            },
            key: ContentKey::new(PROVIDER_ID, work.id)?,
            title: work.title.into(),
            authors: vec![work.author.into()],
            description: Some(work.description.into()),
            cover: Some(PageSource::Https { url: cover.clone() }),
            language: Some("en".into()),
            license: License {
                name: "Public domain".into(),
                url: Some("https://creativecommons.org/publicdomain/mark/1.0/".into()),
                attribution: Some(format!(
                    "{} by {}. {}",
                    work.title, work.author, self.manifest.attribution
                )),
                allows_offline: true,
            },
        })
    }
}

#[async_trait]
impl Provider for Commons {
    fn manifest(&self) -> &ProviderManifest {
        &self.manifest
    }

    /// Healthy means every listed file exists, is still public domain and is
    /// served from an address the app may request.
    async fn health_check(&self) -> Result<()> {
        let files = self.fetch().await?;
        let missing = all_files().filter(|f| !files.contains_key(*f)).count();
        if missing > 0 {
            return Err(CoreError::ProviderUnavailable(format!(
                "{missing} files are missing or no longer marked public domain"
            )));
        }
        if files.values().any(|url| self.policy.parse(url).is_err()) {
            return Err(CoreError::ProviderUnavailable(
                "pictures are served from a host the app does not allow".into(),
            ));
        }
        Ok(())
    }

    async fn search(&self, query: &str, language: Option<&str>) -> Result<Vec<Content>> {
        if language.is_some_and(|l| l != "en") {
            return Ok(Vec::new());
        }
        let query = query.trim().to_lowercase();
        let found: Vec<_> = WORKS
            .iter()
            .filter(|w| {
                w.title.to_lowercase().contains(&query) || w.author.to_lowercase().contains(&query)
            })
            .collect();
        if found.is_empty() {
            return Ok(Vec::new());
        }
        let files = self.files().await?;
        found
            .into_iter()
            .map(|work| self.content(work, &files))
            .collect()
    }

    async fn details(&self, content_id: &SourceId) -> Result<Content> {
        let work = work(content_id)?;
        let files = self.files().await?;
        self.content(work, &files)
    }

    async fn chapters(&self, content_id: &SourceId) -> Result<Vec<Chapter>> {
        let work = work(content_id)?;
        let key = ContentKey::new(PROVIDER_ID, work.id)?;
        let files = self.files().await?;
        work.chapters
            .iter()
            .zip(1..)
            .filter(|(issue, _)| issue.files.iter().any(|f| files.contains_key(*f)))
            .map(|(issue, order)| {
                Ok(Chapter {
                    content: key.clone(),
                    id: SourceId::new(issue.id)?,
                    order,
                    title: issue.title.into(),
                    language: Some("en".into()),
                })
            })
            .collect()
    }

    async fn pages(&self, content_id: &SourceId, chapter_id: &SourceId) -> Result<Vec<PageRef>> {
        let issue = work(content_id)?
            .chapters
            .iter()
            .find(|c| c.id == chapter_id.as_str())
            .ok_or(CoreError::NotFound)?;
        let files = self.files().await?;
        Ok(issue
            .files
            .iter()
            .filter_map(|name| files.get(*name))
            .zip(0..)
            .map(|(url, index)| PageRef {
                index,
                source: PageSource::Https { url: url.clone() },
            })
            .collect())
    }

    async fn download(&self, url: &str, target: PathBuf) -> Result<()> {
        self.http
            .download_image(url, target, MAX_IMAGE_BYTES)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    /// Synthetic answers in the shape the API documents.
    async fn setup(license_of: fn(&str) -> &'static str) -> (MockServer, Commons) {
        let server = MockServer::start().await;
        let pages: Vec<_> = all_files()
            .map(|name| {
                serde_json::json!({
                    "title": format!("File:{name}"),
                    "imageinfo": [{
                        "thumburl": format!("{}/{}", server.uri(), name.replace(' ', "_")),
                        "extmetadata": {"LicenseShortName": {"value": license_of(name)}},
                    }],
                })
            })
            .collect();
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"query": {"pages": pages}})),
            )
            .mount(&server)
            .await;
        let mut policy = NetworkPolicy::for_hosts(["127.0.0.1"]);
        policy.allow_http_loopback = true;
        policy.min_request_interval = Duration::ZERO;
        let provider = Commons::with_policy(&server.uri(), policy).unwrap();
        (server, provider)
    }

    fn id(value: &str) -> SourceId {
        SourceId::new(value).unwrap()
    }

    #[test]
    fn the_shipped_manifest_is_valid() {
        Commons::new().unwrap().manifest().validate().unwrap();
    }

    #[tokio::test]
    async fn lists_issues_and_their_pages_in_order() {
        let (_server, provider) = setup(|_| "Public domain").await;
        provider.health_check().await.unwrap();
        assert_eq!(provider.search("mccay", None).await.unwrap().len(), 1);
        assert!(provider.search("", Some("id")).await.unwrap().is_empty());
        let chapters = provider.chapters(&id("little-nemo-1905")).await.unwrap();
        assert_eq!(chapters.len(), 3);
        let pages = provider
            .pages(&id("little-nemo-1905"), &chapters[1].id)
            .await
            .unwrap();
        assert_eq!(pages.len(), 2);
        assert!(
            matches!(&pages[1].source, PageSource::Https { url } if url.ends_with("11-26.jpg"))
        );
    }

    #[tokio::test]
    async fn a_file_that_is_not_public_domain_is_left_out() {
        let (_server, provider) = setup(|name| {
            if name.contains("10-15") {
                "CC BY-NC 4.0"
            } else {
                "Public domain"
            }
        })
        .await;
        let chapters = provider.chapters(&id("little-nemo-1905")).await.unwrap();
        assert_eq!(chapters.len(), 2);
        let pages = provider
            .pages(&id("little-nemo-1905"), &id("1905-10"))
            .await
            .unwrap();
        assert!(pages.is_empty());
        assert!(provider.health_check().await.is_err());
    }

    #[tokio::test]
    async fn pictures_on_an_unlisted_host_make_the_source_unhealthy() {
        let (server, _) = setup(|_| "Public domain").await;
        // Same answers, but the policy no longer covers the picture addresses.
        let mut policy = NetworkPolicy::for_hosts(["localhost"]);
        policy.allow_http_loopback = true;
        policy.min_request_interval = Duration::ZERO;
        let api = server.uri().replace("127.0.0.1", "localhost");
        let provider = Commons::with_policy(&api, policy).unwrap();
        assert!(matches!(
            provider.health_check().await,
            Err(CoreError::ProviderUnavailable(_))
        ));
    }

    #[tokio::test]
    async fn nothing_is_shown_when_no_file_is_public_domain() {
        let (_server, provider) = setup(|_| "Fair use").await;
        let result = provider.details(&id("little-nemo-1905")).await;
        assert!(matches!(result, Err(CoreError::NotPermitted(_))));
    }

    /// Talks to the real site. Run explicitly: `cargo test -- --ignored`.
    #[tokio::test]
    #[ignore = "needs the network"]
    async fn live_api_still_matches() {
        let provider = Commons::new().unwrap();
        provider.health_check().await.unwrap();
        let work = id("little-nemo-1905");
        for chapter in provider.chapters(&work).await.unwrap() {
            for page in provider.pages(&work, &chapter.id).await.unwrap() {
                let PageSource::Https { url } = &page.source else {
                    panic!("expected an address");
                };
                let target = std::env::temp_dir()
                    .join(format!("rustoon-commons-{}-{}", chapter.order, page.index));
                println!("{}: {url}", chapter.title);
                provider.download(url, target.clone()).await.unwrap();
                let bytes = std::fs::read(&target).unwrap();
                std::fs::remove_file(target).unwrap();
                println!("{}: {} bytes from {url}", chapter.title, bytes.len());
                assert!(bytes.starts_with(&[0xFF, 0xD8, 0xFF]) && bytes.len() > 20_000);
            }
        }
    }
}
