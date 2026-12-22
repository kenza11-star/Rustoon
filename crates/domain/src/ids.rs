//! Stable identifiers. Titles are never used as identity.

use serde::{Deserialize, Serialize};

use crate::{CoreError, Result};

/// Identifies a provider: 1-64 characters of `a-z`, `0-9`, `-` or `_`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProviderId(String);

/// An identifier that is only unique inside one provider (or one content).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SourceId(String);

macro_rules! string_id {
    ($name:ident, $check:expr, $what:literal) => {
        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self> {
                let value = value.into();
                let check: fn(&str) -> bool = $check;
                if check(&value) {
                    Ok(Self(value))
                } else {
                    Err(CoreError::InvalidInput(
                        concat!("malformed ", $what).to_owned(),
                    ))
                }
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = CoreError;
            fn try_from(value: String) -> Result<Self> {
                Self::new(value)
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> String {
                value.0
            }
        }
    };
}

string_id!(
    ProviderId,
    |v| !v.is_empty()
        && v.len() <= 64
        && v.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'),
    "provider id"
);
string_id!(
    SourceId,
    |v| !v.is_empty() && v.len() <= 512 && !v.chars().any(char::is_control),
    "source id"
);

/// Globally unique identity of a title: the provider plus its own id for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ContentKey {
    pub provider_id: ProviderId,
    pub content_id: SourceId,
}

impl ContentKey {
    pub fn new(provider_id: impl Into<String>, content_id: impl Into<String>) -> Result<Self> {
        Ok(Self {
            provider_id: ProviderId::new(provider_id)?,
            content_id: SourceId::new(content_id)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_ids_are_restricted() {
        assert!(ProviderId::new("open-catalog_2").is_ok());
        for bad in ["", "Upper", "has space", "../etc", &"a".repeat(65)] {
            assert!(ProviderId::new(bad).is_err(), "{bad:?} was accepted");
        }
    }

    #[test]
    fn source_ids_reject_control_characters() {
        assert!(SourceId::new("series/12?lang=id").is_ok());
        assert!(SourceId::new("a\nb").is_err());
        assert!(SourceId::new("").is_err());
    }
}
