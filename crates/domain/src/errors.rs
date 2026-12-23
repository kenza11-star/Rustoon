/// Errors shared by every layer above the domain.
#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("not found")]
    NotFound,
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("provider unavailable: {0}")]
    ProviderUnavailable(String),
    #[error("not permitted: {0}")]
    NotPermitted(String),
}

pub type Result<T, E = CoreError> = std::result::Result<T, E>;
