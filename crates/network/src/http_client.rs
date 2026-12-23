use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::{Client, Response, StatusCode, header, redirect};
use rustoon_domain::{CoreError, Result};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep, sleep_until};

use crate::NetworkPolicy;

const USER_AGENT: &str = concat!(
    "Rustoon/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/kenza11-star/Rustoon)"
);

pub struct HttpClient {
    client: Client,
    policy: NetworkPolicy,
    next_request: Mutex<Instant>,
}

fn network(reason: &str) -> CoreError {
    CoreError::Network(reason.to_owned())
}

/// Describes a transport failure without repeating the address.
fn describe(error: &reqwest::Error) -> CoreError {
    network(if error.is_timeout() {
        "the request timed out"
    } else if error.is_redirect() {
        "redirect refused"
    } else if error.is_connect() {
        "could not connect"
    } else {
        "the transfer failed"
    })
}

/// Deletes a partial download when the transfer fails or is cancelled.
struct Partial<'a>(Option<&'a Path>);

impl Drop for Partial<'_> {
    fn drop(&mut self) {
        if let Some(path) = self.0 {
            let _ = std::fs::remove_file(path);
        }
    }
}

impl HttpClient {
    pub fn new(policy: NetworkPolicy) -> Result<Self> {
        let redirect_policy = policy.clone();
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(policy.connect_timeout)
            .timeout(policy.total_timeout)
            .redirect(redirect::Policy::custom(move |attempt| {
                if attempt.previous().len() >= 5 || !redirect_policy.permits(attempt.url()) {
                    attempt.error("redirect outside policy")
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .map_err(|_| network("cannot start the HTTP client"))?;
        Ok(Self {
            client,
            policy,
            next_request: Mutex::new(Instant::now()),
        })
    }

    async fn wait_for_turn(&self) {
        let mut next = self.next_request.lock().await;
        sleep_until(*next).await;
        *next = Instant::now() + self.policy.min_request_interval;
    }

    async fn get(&self, url: &str) -> Result<Response> {
        let url = self.policy.parse(url)?;
        let mut attempt = 0;
        loop {
            self.wait_for_turn().await;
            let backoff = Duration::from_millis(300 << attempt);
            let (error, wait) = match self.client.get(url.clone()).send().await {
                Ok(response) if response.status().is_success() => return Ok(response),
                Ok(response) if response.status() == StatusCode::NOT_FOUND => {
                    return Err(CoreError::NotFound);
                }
                Ok(response) => {
                    let status = response.status();
                    let transient = status.is_server_error()
                        || status == StatusCode::TOO_MANY_REQUESTS
                        || status == StatusCode::REQUEST_TIMEOUT;
                    let error = network(&format!("server answered {}", status.as_u16()));
                    let retry_after = response
                        .headers()
                        .get(header::RETRY_AFTER)
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse().ok())
                        .map(Duration::from_secs);
                    match retry_after {
                        // The server asked for a long pause: report it instead of
                        // hammering it or blocking the reader.
                        Some(wait) if wait > self.policy.max_retry_wait => return Err(error),
                        _ if !transient => return Err(error),
                        wait => (error, wait.unwrap_or(backoff)),
                    }
                }
                Err(error) if error.is_redirect() => return Err(describe(&error)),
                Err(error) => (describe(&error), backoff),
            };
            if attempt >= self.policy.max_retries {
                return Err(error);
            }
            attempt += 1;
            sleep(wait).await;
        }
    }

    /// Reads a small document such as a JSON index.
    pub async fn get_bytes(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let mut response = self.get(url).await?;
        if response.content_length().is_some_and(|n| n > max_bytes) {
            return Err(network("response is too large"));
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| describe(&e))? {
            if (body.len() + chunk.len()) as u64 > max_bytes {
                return Err(network("response is too large"));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    /// Streams an image into `target` without holding it in memory. The file is
    /// removed again if anything goes wrong or the future is dropped.
    pub async fn download_image(&self, url: &str, target: PathBuf, max_bytes: u64) -> Result<u64> {
        let mut response = self.get(url).await?;
        let is_image = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("image/"));
        if !is_image {
            return Err(network("the server did not send an image"));
        }
        if response.content_length().is_some_and(|n| n > max_bytes) {
            return Err(network("image is too large"));
        }
        let io = |_| CoreError::Storage("cannot write the download".to_owned());
        let mut file = tokio::fs::File::create(&target).await.map_err(io)?;
        let mut partial = Partial(Some(&target));
        let mut written = 0u64;
        while let Some(chunk) = response.chunk().await.map_err(|e| describe(&e))? {
            written += chunk.len() as u64;
            if written > max_bytes {
                return Err(network("image is too large"));
            }
            file.write_all(&chunk).await.map_err(io)?;
        }
        file.flush().await.map_err(io)?;
        partial.0 = None;
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn client() -> HttpClient {
        let mut policy = NetworkPolicy::for_hosts(["127.0.0.1"]);
        policy.allow_http_loopback = true;
        policy.min_request_interval = Duration::ZERO;
        policy.total_timeout = Duration::from_secs(5);
        HttpClient::new(policy).unwrap()
    }

    async fn server(route: &str, response: ResponseTemplate) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(path(route))
            .respond_with(response)
            .mount(&server)
            .await;
        server
    }

    #[tokio::test]
    async fn retries_transient_errors_a_bounded_number_of_times() {
        let s = server(
            "/x",
            ResponseTemplate::new(503).insert_header("retry-after", "0"),
        )
        .await;
        let result = client().get_bytes(&format!("{}/x", s.uri()), 10).await;
        assert!(matches!(result, Err(CoreError::Network(_))));
        assert_eq!(s.received_requests().await.unwrap().len(), 3);
    }

    #[tokio::test]
    async fn long_retry_after_is_not_waited_out_or_retried() {
        let s = server(
            "/x",
            ResponseTemplate::new(429).insert_header("retry-after", "3600"),
        )
        .await;
        assert!(
            client()
                .get_bytes(&format!("{}/x", s.uri()), 10)
                .await
                .is_err()
        );
        assert_eq!(s.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn client_errors_are_not_retried() {
        let s = server("/x", ResponseTemplate::new(403)).await;
        assert!(
            client()
                .get_bytes(&format!("{}/x", s.uri()), 10)
                .await
                .is_err()
        );
        assert_eq!(s.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn redirects_cannot_leave_the_allow_list() {
        let redirect =
            ResponseTemplate::new(302).insert_header("location", "https://elsewhere.test/");
        let s = server("/x", redirect).await;
        let result = client().get_bytes(&format!("{}/x", s.uri()), 10).await;
        assert_eq!(result, Err(network("redirect refused")));
    }

    #[tokio::test]
    async fn size_and_type_limits_leave_no_file_behind() {
        let big = ResponseTemplate::new(200).set_body_raw(vec![1u8; 100], "image/png");
        let s = server("/x", big).await;
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("page");
        let url = format!("{}/x", s.uri());
        assert!(
            client()
                .download_image(&url, target.clone(), 50)
                .await
                .is_err()
        );
        assert!(!target.exists());
        assert_eq!(
            client().download_image(&url, target.clone(), 500).await,
            Ok(100)
        );

        let text = ResponseTemplate::new(200).set_body_string("<html>");
        let s = server("/y", text).await;
        let other = dir.path().join("other");
        let url = format!("{}/y", s.uri());
        assert!(
            client()
                .download_image(&url, other.clone(), 500)
                .await
                .is_err()
        );
        assert!(!other.exists());
    }
}
