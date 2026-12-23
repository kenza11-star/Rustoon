//! Chapters kept for offline reading, only where the license allows it. Unlike
//! the cache these files are never evicted; the user removes them.

use std::path::{Path, PathBuf};

use rustoon_application::{DownloadJob, DownloadStore};

use crate::{ContentKey, CoreError, PageSource, Result, Rustoon, SourceId, asset_key};

fn io_error(error: std::io::Error) -> CoreError {
    CoreError::Storage(format!("offline files: {error}"))
}

pub(crate) fn present(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
}

impl Rustoon {
    pub(crate) fn offline_path(&self, key: &ContentKey, source: &PageSource) -> PathBuf {
        self.offline_dir.join(asset_key(&key.provider_id, source))
    }

    pub fn download_status(
        &self,
        key: &ContentKey,
        chapter: &SourceId,
    ) -> Result<Option<DownloadJob>> {
        self.db.download_job(key, chapter)
    }

    pub fn downloads(&self) -> Result<Vec<DownloadJob>> {
        self.db.download_jobs()
    }

    /// Saves every page of a chapter. Pages already saved are kept, so a
    /// cancelled or failed download continues where it stopped.
    pub async fn download_chapter(
        &self,
        key: &ContentKey,
        chapter: &SourceId,
    ) -> Result<DownloadJob> {
        if !self.content(key)?.license.allows_offline {
            return Err(CoreError::NotPermitted(
                "the license does not allow offline copies".into(),
            ));
        }
        let pages = self.pages(key, chapter).await?;
        std::fs::create_dir_all(&self.offline_dir).map_err(io_error)?;
        let mut job = DownloadJob {
            content: key.clone(),
            chapter_id: chapter.clone(),
            completed: 0,
            total: u32::try_from(pages.len()).unwrap_or(u32::MAX),
        };
        self.db.save_download_job(&job)?;
        for page in &pages {
            let target = self.offline_path(key, &page.source);
            if !present(&target) {
                let ready = self.asset_file(&key.provider_id, &page.source).await?;
                // Copy, then rename, so a half written file is never trusted.
                let partial = target.with_extension("part");
                std::fs::copy(ready, &partial).map_err(io_error)?;
                std::fs::rename(&partial, &target).map_err(io_error)?;
            }
            job.completed += 1;
            self.db.save_download_job(&job)?;
        }
        Ok(job)
    }

    pub async fn remove_download(&self, key: &ContentKey, chapter: &SourceId) -> Result<()> {
        if self.db.download_job(key, chapter)?.is_none() {
            return Ok(());
        }
        for page in self.pages(key, chapter).await? {
            match std::fs::remove_file(self.offline_path(key, &page.source)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io_error(e)),
                _ => {}
            }
        }
        self.db.remove_download_job(key, chapter)
    }
}
