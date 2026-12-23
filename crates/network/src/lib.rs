//! HTTP with one policy for everything: HTTPS only, an explicit host allow list,
//! timeouts, bounded retries, a request interval and size limits.
//! URLs are never logged and never placed in error messages.

mod http_client;
mod policy;

pub use http_client::HttpClient;
pub use policy::NetworkPolicy;
