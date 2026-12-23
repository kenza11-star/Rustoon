use crate::CacheEntry;

/// Keys to delete, least recently used first, until the total fits `quota_bytes`.
/// `keep` is never chosen, even when it alone exceeds the quota.
pub fn select_evictions(entries: &[CacheEntry], quota_bytes: u64, keep: &str) -> Vec<String> {
    let mut total: u64 = entries.iter().map(|e| e.bytes).sum();
    let mut candidates: Vec<_> = entries.iter().filter(|e| e.key != keep).collect();
    candidates.sort_by_key(|e| (e.last_access_unix_ms, &e.key));
    candidates
        .into_iter()
        .take_while(|entry| {
            let over = total > quota_bytes;
            if over {
                total -= entry.bytes;
            }
            over
        })
        .map(|e| e.key.clone())
        .collect()
}
