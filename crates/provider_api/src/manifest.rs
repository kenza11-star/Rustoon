use rustoon_domain::{CoreError, ProviderId, Result};

use crate::{Capability, ContentCategory, SourceKind};

/// Version of the [`crate::Provider`] contract. Raise it when a change would
/// make an older provider misbehave; providers built for another version are
/// not loaded.
pub const PROVIDER_API_VERSION: u32 = 1;

/// What a provider is, what it may contact and under which permission it works.
#[derive(Debug, Clone)]
pub struct ProviderManifest {
    pub id: ProviderId,
    pub name: String,
    pub version: u32,
    /// The [`PROVIDER_API_VERSION`] the provider was written for.
    pub api_version: u32,
    pub kind: SourceKind,
    pub categories: Vec<ContentCategory>,
    /// Where the content and its metadata come from.
    pub provenance_url: String,
    pub languages: Vec<String>,
    pub capabilities: Vec<Capability>,
    /// The only hosts this provider's requests and images may use.
    pub allowed_hosts: Vec<String>,
    /// License or permission that allows the integration.
    pub permission: String,
    /// Where that permission can be checked.
    pub permission_url: String,
    pub attribution: String,
}

impl ProviderManifest {
    pub fn supports(&self, capability: Capability) -> bool {
        self.capabilities.contains(&capability)
    }

    pub fn compatible(&self) -> bool {
        self.api_version == PROVIDER_API_VERSION
    }

    /// A provider without a stated permission and attribution is refused.
    pub fn validate(&self) -> Result<()> {
        let missing = |what: &str| Err(CoreError::NotPermitted(format!("manifest lacks {what}")));
        if self.name.trim().is_empty() {
            return missing("a name");
        }
        if self.version == 0 {
            return missing("a version");
        }
        if !self.compatible() {
            return Err(CoreError::ProviderUnavailable(format!(
                "built for provider API {}, this app has {PROVIDER_API_VERSION}",
                self.api_version
            )));
        }
        if self.languages.is_empty() || self.categories.is_empty() {
            return missing("a language and a category");
        }
        if !self.provenance_url.starts_with("https://") {
            return missing("a provenance address");
        }
        if self.capabilities.is_empty() {
            return missing("capabilities");
        }
        if self.permission.trim().is_empty() || !self.permission_url.starts_with("https://") {
            return missing("a permission statement");
        }
        if self.attribution.trim().is_empty() {
            return missing("attribution");
        }
        if self.allowed_hosts.iter().any(|h| {
            h.is_empty()
                || !h
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
        }) {
            return missing("plain host names");
        }
        Ok(())
    }
}
