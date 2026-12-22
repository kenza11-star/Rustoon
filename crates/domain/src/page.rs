use serde::{Deserialize, Serialize};

/// Where the bytes of a page or cover come from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PageSource {
    /// Drawn on the device by the demo provider. No download involved.
    Generated { seed: String },
    /// Fetched over HTTPS from a permitted source.
    Https { url: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRef {
    /// Zero based position inside the chapter.
    pub index: u32,
    pub source: PageSource,
}
