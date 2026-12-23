//! Runs core futures on a Tokio runtime and hands the results to GPUI.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use rustoon_core::{Result, Rustoon};
use tokio::runtime::Runtime;
use tokio::task::{JoinError, JoinHandle};

/// Cancels the work, including its network transfer, when dropped.
pub struct Job<T>(JoinHandle<T>);

impl<T> Future for Job<T> {
    type Output = std::result::Result<T, JoinError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(cx)
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[derive(Clone)]
pub struct Backend {
    pub app: Arc<Rustoon>,
    runtime: Arc<Runtime>,
}

impl Backend {
    pub fn open(data: PathBuf) -> Result<Self> {
        let app = Rustoon::open(&data.join("data"), &data.join("cache"))?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| rustoon_core::CoreError::Storage(e.to_string()))?;
        Ok(Self {
            app: Arc::new(app),
            runtime: Arc::new(runtime),
        })
    }

    pub fn run<T, F>(&self, work: impl FnOnce(Arc<Rustoon>) -> F) -> Job<T>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        Job(self.runtime.spawn(work(self.app.clone())))
    }
}

/// The per-user folder for application data.
pub fn data_folder() -> PathBuf {
    if let Some(path) = std::env::var_os("RUSTOON_DATA_DIR") {
        return path.into();
    }
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(target_os = "windows") {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("rustoon")
}
