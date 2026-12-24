//! Sources Rustoon has no documented permission to read. They are only links:
//! the app requests nothing from them and shows none of their content.

use rustoon_provider_api::ContentCategory;

#[derive(Debug, Clone, Copy)]
pub struct LinkedSource {
    pub id: &'static str,
    pub name: &'static str,
    /// The official website, opened outside the app.
    pub url: &'static str,
    pub languages: &'static [&'static str],
    pub categories: &'static [ContentCategory],
}

const LINKED: [LinkedSource; 3] = [
    LinkedSource {
        id: "mangaplus",
        name: "MANGA Plus by SHUEISHA",
        url: "https://mangaplus.shueisha.co.jp/",
        languages: &["en", "id"],
        categories: &[ContentCategory::Manga],
    },
    LinkedSource {
        id: "webtoon",
        name: "WEBTOON",
        url: "https://www.webtoons.com/",
        languages: &["en", "id"],
        categories: &[ContentCategory::Webtoon],
    },
    LinkedSource {
        id: "viz",
        name: "VIZ",
        url: "https://www.viz.com/",
        languages: &["en"],
        categories: &[ContentCategory::Manga],
    },
];

pub fn linked_sources() -> &'static [LinkedSource] {
    &LINKED
}
