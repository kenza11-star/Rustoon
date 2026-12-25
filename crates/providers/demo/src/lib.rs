//! Original sample titles, released as CC0, used for development and tests.
//! Pages are drawn on the device, so nothing copyrighted is bundled.

mod provider;
mod render;

pub use provider::DemoProvider;

use rustoon_domain::{
    Chapter, Content, ContentKey, CoreError, License, PageRef, PageSource, Result, SourceId,
};

pub const PROVIDER_ID: &str = "demo";

struct Title {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    language: &'static str,
    chapters: u32,
}

const TITLES: [Title; 3] = [
    Title {
        id: "paper-lighthouse",
        title: "The Paper Lighthouse",
        description: "A keeper folds a new lantern every night to guide the boats home.",
        language: "en",
        chapters: 3,
    },
    Title {
        id: "hujan-di-atap",
        title: "Hujan di Atap",
        description: "Dua saudara menghitung tetes hujan sampai listrik menyala kembali.",
        language: "id",
        chapters: 2,
    },
    Title {
        id: "long-strip",
        title: "Down the Long Stairs",
        description: "A tall vertical strip for testing continuous scrolling.",
        language: "en",
        chapters: 1,
    },
];

fn license() -> License {
    License {
        name: "CC0-1.0".into(),
        url: Some("https://creativecommons.org/publicdomain/zero/1.0/".into()),
        attribution: Some("Rustoon sample content".into()),
        allows_offline: true,
    }
}

fn key(id: &str) -> ContentKey {
    ContentKey::new(PROVIDER_ID, id).expect("demo identifiers are valid")
}

fn to_content(title: &Title) -> Content {
    Content {
        meta: rustoon_domain::ContentMeta {
            genres: vec!["Sample".into()],
            ..Default::default()
        },
        key: key(title.id),
        title: title.title.into(),
        authors: vec!["Rustoon".into()],
        description: Some(title.description.into()),
        cover: Some(PageSource::Generated {
            seed: format!("{}/cover", title.id),
        }),
        language: Some(title.language.into()),
        license: license(),
    }
}

pub fn catalog() -> Vec<Content> {
    TITLES.iter().map(to_content).collect()
}

/// Titles whose name contains `query`, optionally in one language.
pub fn search(query: &str, language: Option<&str>) -> Vec<Content> {
    let query = query.trim().to_lowercase();
    catalog()
        .into_iter()
        .filter(|c| c.title.to_lowercase().contains(&query))
        .filter(|c| language.is_none() || c.language.as_deref() == language)
        .collect()
}

pub fn chapters(content: &ContentKey) -> Vec<Chapter> {
    let Some(title) = TITLES.iter().find(|t| &key(t.id) == content) else {
        return Vec::new();
    };
    (1..=title.chapters)
        .map(|number| Chapter {
            content: content.clone(),
            id: SourceId::new(format!("ch{number}")).expect("demo identifiers are valid"),
            order: number,
            title: format!("Chapter {number}"),
            language: Some(title.language.into()),
        })
        .collect()
}

/// Page list of a sample chapter.
pub fn pages(content: &ContentKey, chapter: &SourceId) -> Result<Vec<PageRef>> {
    if !chapters(content).iter().any(|c| &c.id == chapter) {
        return Err(CoreError::NotFound);
    }
    let count = if content.content_id.as_str() == "long-strip" {
        12
    } else {
        8
    };
    Ok((0..count)
        .map(|index| PageRef {
            index,
            source: PageSource::Generated {
                seed: format!(
                    "{}/{}/{index}",
                    content.content_id.as_str(),
                    chapter.as_str()
                ),
            },
        })
        .collect())
}

/// Renders the image behind a `Generated` page source as PNG bytes.
pub fn render(seed: &str) -> Result<Vec<u8>> {
    let mut parts = seed.split('/');
    let title = parts.next().unwrap_or_default();
    let last = seed.rsplit('/').next().unwrap_or_default();
    if !TITLES.iter().any(|t| t.id == title) {
        return Err(CoreError::NotFound);
    }
    let (number, width, height) = match last.parse::<u32>() {
        Ok(index) if title == "long-strip" => (index + 1, 800, 2400),
        Ok(index) => (index + 1, 800, 1200),
        Err(_) => (1, 600, 900),
    };
    render::page_png(seed, number, width, height)
        .map_err(|e| CoreError::Storage(format!("cannot draw the sample page: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_title_has_chapters_and_an_open_license() {
        for content in catalog() {
            assert!(!chapters(&content.key).is_empty());
            assert_eq!(content.license.name, "CC0-1.0");
        }
        assert!(chapters(&key("missing")).is_empty());
    }

    #[test]
    fn pages_render_deterministically() {
        let content = key("paper-lighthouse");
        let list = pages(&content, &SourceId::new("ch1").unwrap()).unwrap();
        assert_eq!(list.len(), 8);
        let PageSource::Generated { seed } = &list[0].source else {
            panic!("demo pages are generated");
        };
        let image = render(seed).unwrap();
        assert!(image.starts_with(b"\x89PNG"));
        assert_eq!(image, render(seed).unwrap());
        assert!(render("unknown/ch1/0").is_err());
        assert!(pages(&content, &SourceId::new("ch99").unwrap()).is_err());
    }
}
