//! A size-bounded, least-recently-used file cache for page images. The files
//! live in an app-private folder; only their metadata goes to the index.

mod cache_policy;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rustoon_domain::{CoreError, Result};
use sha2::{Digest, Sha256};

pub use cache_policy::select_evictions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    pub key: String,
    pub bytes: u64,
    pub last_access_unix_ms: i64,
}

/// Metadata store for cached files. Implemented by the storage crate.
pub trait CacheIndex {
    fn cache_entry(&self, key: &str) -> Result<Option<CacheEntry>>;
    fn put_cache_entry(&self, entry: &CacheEntry) -> Result<()>;
    fn remove_cache_entry(&self, key: &str) -> Result<()>;
    fn cache_entries(&self) -> Result<Vec<CacheEntry>>;
}

/// A stable file name for any description of an asset.
pub fn cache_key(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        // Length prefixes keep ["ab", "c"] and ["a", "bc"] apart.
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn io_error(error: io::Error) -> CoreError {
    CoreError::Storage(format!("cache: {error}"))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

pub struct FileCache<I> {
    root: PathBuf,
    quota_bytes: u64,
    index: std::sync::Arc<I>,
    next_temp: AtomicU64,
}

impl<I: CacheIndex> FileCache<I> {
    pub fn open(root: &Path, quota_bytes: u64, index: std::sync::Arc<I>) -> Result<Self> {
        fs::create_dir_all(root).map_err(io_error)?;
        // Leftovers of interrupted writes are never valid.
        for entry in fs::read_dir(root).map_err(io_error)?.flatten() {
            if entry.path().extension().is_some_and(|e| e == "tmp") {
                let _ = fs::remove_file(entry.path());
            }
        }
        Ok(Self {
            root: root.to_owned(),
            quota_bytes,
            index,
            next_temp: AtomicU64::new(0),
        })
    }

    fn path(&self, key: &str) -> Result<PathBuf> {
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(CoreError::InvalidInput("malformed cache key".into()));
        }
        Ok(self.root.join(key))
    }

    /// The cached file, if it is present and complete. Damaged entries are dropped.
    pub fn get(&self, key: &str) -> Result<Option<PathBuf>> {
        let path = self.path(key)?;
        let Some(mut entry) = self.index.cache_entry(key)? else {
            return Ok(None);
        };
        if fs::metadata(&path).map(|m| m.len()).ok() != Some(entry.bytes) {
            self.remove(key)?;
            return Ok(None);
        }
        entry.last_access_unix_ms = now_ms();
        self.index.put_cache_entry(&entry)?;
        Ok(Some(path))
    }

    /// A fresh file name to stream a download into before [`Self::commit`].
    pub fn temp_path(&self) -> PathBuf {
        let n = self.next_temp.fetch_add(1, Ordering::Relaxed);
        self.root.join(format!("{}-{n}.tmp", std::process::id()))
    }

    /// Moves a completed temporary file into the cache and trims older files.
    pub fn commit(&self, key: &str, temp: &Path) -> Result<PathBuf> {
        let path = self.path(key)?;
        let bytes = fs::metadata(temp).map_err(io_error)?.len();
        fs::rename(temp, &path).map_err(io_error)?;
        self.index.put_cache_entry(&CacheEntry {
            key: key.to_owned(),
            bytes,
            last_access_unix_ms: now_ms(),
        })?;
        for old in select_evictions(&self.index.cache_entries()?, self.quota_bytes, key) {
            self.remove(&old)?;
        }
        Ok(path)
    }

    pub fn put_bytes(&self, key: &str, bytes: &[u8]) -> Result<PathBuf> {
        let temp = self.temp_path();
        fs::write(&temp, bytes).map_err(io_error)?;
        self.commit(key, &temp)
    }

    /// Forgets an entry, for example after it failed to decode.
    pub fn remove(&self, key: &str) -> Result<()> {
        match fs::remove_file(self.path(key)?) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(io_error(e)),
            _ => {}
        }
        self.index.remove_cache_entry(key)
    }

    pub fn size_bytes(&self) -> Result<u64> {
        Ok(self.index.cache_entries()?.iter().map(|e| e.bytes).sum())
    }

    pub fn clear(&self) -> Result<()> {
        for entry in self.index.cache_entries()? {
            self.remove(&entry.key)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Default)]
    struct Memory(Mutex<BTreeMap<String, CacheEntry>>);

    impl CacheIndex for Memory {
        fn cache_entry(&self, key: &str) -> Result<Option<CacheEntry>> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn put_cache_entry(&self, entry: &CacheEntry) -> Result<()> {
            self.0
                .lock()
                .unwrap()
                .insert(entry.key.clone(), entry.clone());
            Ok(())
        }
        fn remove_cache_entry(&self, key: &str) -> Result<()> {
            self.0.lock().unwrap().remove(key);
            Ok(())
        }
        fn cache_entries(&self) -> Result<Vec<CacheEntry>> {
            Ok(self.0.lock().unwrap().values().cloned().collect())
        }
    }

    #[test]
    fn stays_within_quota_and_keeps_the_newest_file() {
        let dir = tempfile::tempdir().unwrap();
        let cache = FileCache::open(dir.path(), 10, Arc::new(Memory::default())).unwrap();
        let keys: Vec<_> = ["a", "b", "c"].iter().map(|n| cache_key(&[n])).collect();
        for key in &keys {
            cache.put_bytes(key, &[0; 4]).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(cache.get(&keys[0]).unwrap().is_none());
        assert!(cache.get(&keys[2]).unwrap().is_some());
        assert_eq!(cache.size_bytes().unwrap(), 8);
    }

    #[test]
    fn damaged_files_are_evicted() {
        let dir = tempfile::tempdir().unwrap();
        let cache = FileCache::open(dir.path(), 100, Arc::new(Memory::default())).unwrap();
        let key = cache_key(&["page"]);
        let path = cache.put_bytes(&key, b"complete").unwrap();
        fs::write(&path, b"cut").unwrap();
        assert!(cache.get(&key).unwrap().is_none());
        assert!(!path.exists());
    }

    #[test]
    fn keys_cannot_escape_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let cache = FileCache::open(dir.path(), 100, Arc::new(Memory::default())).unwrap();
        assert!(cache.get("../secret").is_err());
        assert_ne!(cache_key(&["ab", "c"]), cache_key(&["a", "bc"]));
    }
}
