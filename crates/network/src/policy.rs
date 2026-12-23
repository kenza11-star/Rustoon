use std::time::Duration;

use reqwest::Url;
use rustoon_domain::{CoreError, Result};

#[derive(Debug, Clone)]
pub struct NetworkPolicy {
    /// Exact host names that may be contacted, including after redirects.
    pub allowed_hosts: Vec<String>,
    /// Lets tests talk to a mock server on this machine over plain HTTP.
    pub allow_http_loopback: bool,
    pub connect_timeout: Duration,
    pub total_timeout: Duration,
    /// Extra attempts for GET requests that failed transiently.
    pub max_retries: u32,
    /// Longest `Retry-After` that is waited out; longer ones are reported.
    pub max_retry_wait: Duration,
    /// Minimum spacing between requests of one client.
    pub min_request_interval: Duration,
}

impl NetworkPolicy {
    pub fn for_hosts<I: IntoIterator<Item = S>, S: Into<String>>(hosts: I) -> Self {
        Self {
            allowed_hosts: hosts.into_iter().map(Into::into).collect(),
            allow_http_loopback: false,
            connect_timeout: Duration::from_secs(10),
            total_timeout: Duration::from_secs(60),
            max_retries: 2,
            max_retry_wait: Duration::from_secs(10),
            min_request_interval: Duration::from_millis(100),
        }
    }

    pub fn permits(&self, url: &Url) -> bool {
        let Some(host) = url.host_str() else {
            return false;
        };
        let loopback = matches!(host, "127.0.0.1" | "localhost" | "[::1]");
        let scheme_ok = url.scheme() == "https"
            || (self.allow_http_loopback && loopback && url.scheme() == "http");
        let no_credentials = url.username().is_empty() && url.password().is_none();
        scheme_ok && no_credentials && self.allowed_hosts.iter().any(|h| h == host)
    }

    pub fn parse(&self, url: &str) -> Result<Url> {
        let url =
            Url::parse(url).map_err(|_| CoreError::InvalidInput("malformed address".to_owned()))?;
        if self.permits(&url) {
            Ok(url)
        } else {
            Err(CoreError::NotPermitted(
                "address outside the allow list".to_owned(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_https_hosts_are_permitted() {
        let policy = NetworkPolicy::for_hosts(["example.org"]);
        assert!(policy.parse("https://example.org/a.jpg").is_ok());
        for bad in [
            "http://example.org/a",
            "https://evil.test/a",
            "https://example.org.evil.test/a",
            "https://user:pw@example.org/a",
            "file:///etc/passwd",
            "nonsense",
        ] {
            assert!(policy.parse(bad).is_err(), "{bad} was permitted");
        }
    }

    #[test]
    fn loopback_http_needs_the_test_switch() {
        let mut policy = NetworkPolicy::for_hosts(["127.0.0.1"]);
        assert!(policy.parse("http://127.0.0.1:1/").is_err());
        policy.allow_http_loopback = true;
        assert!(policy.parse("http://127.0.0.1:1/").is_ok());
    }
}
