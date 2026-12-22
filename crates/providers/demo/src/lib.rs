//! Original sample titles, released as CC0, used for development and tests.
//! Pages are drawn on the device, so nothing copyrighted is bundled.

use rustoon_domain::{Chapter, Content, ContentKey, License, PageSource, SourceId};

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
}
