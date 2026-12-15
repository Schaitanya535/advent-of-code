//! Cache with expiry: read-mostly shared state behind an RwLock.
//!
//! Ontology:  a cache has many entries; an entry is a value with an expiry time.
//! States:    an entry is live until `now >= expires_at`; expired entries read as missing
//!            and are removed by `purge`.
//! Shared:    many readers, few writers: `RwLock`. `get` takes the read lock, so readers
//!            never block each other; `put` and `purge` take the write lock.

use std::collections::HashMap;
use std::sync::RwLock;

pub struct TtlCache {
    entries: RwLock<HashMap<String, (String, u64)>>, // key -> (value, expires_at)
    ttl_ms: u64,
}

impl TtlCache {
    pub fn new(ttl_ms: u64) -> Self {
        TtlCache { entries: RwLock::new(HashMap::new()), ttl_ms }
    }

    pub fn put(&self, key: &str, value: &str, now: u64) {
        let mut entries = self.entries.write().unwrap();
        entries.insert(key.to_string(), (value.to_string(), now + self.ttl_ms));
    }

    /// Expired entries read as missing; removing them needs the write lock, so `get`
    /// leaves that to `purge`.
    pub fn get(&self, key: &str, now: u64) -> Option<String> {
        let entries = self.entries.read().unwrap();
        let (value, expires_at) = entries.get(key)?;
        if now < *expires_at { Some(value.clone()) } else { None }
    }

    /// Drop every expired entry; returns how many were removed.
    pub fn purge(&self, now: u64) -> usize {
        let mut entries = self.entries.write().unwrap();
        let before = entries.len();
        entries.retain(|_, (_, expires_at)| now < *expires_at);
        before - entries.len()
    }

    pub fn len(&self) -> usize {
        self.entries.read().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn ttl_cache() {
        let cache = TtlCache::new(100);
        cache.put("a", "1", 0);
        cache.put("b", "2", 50);
        assert_eq!(cache.get("a", 99), Some("1".to_string()));
        assert_eq!(cache.get("a", 100), None); // expired
        assert_eq!(cache.get("b", 100), Some("2".to_string()));
        assert_eq!(cache.purge(100), 1);
        assert_eq!(cache.len(), 1);
        cache.put("a", "3", 100); // re-put refreshes the expiry
        assert_eq!(cache.get("a", 150), Some("3".to_string()));
    }

    #[test]
    fn ttl_cache_readers_and_writer() {
        let cache = TtlCache::new(1_000);
        thread::scope(|s| {
            s.spawn(|| {
                for i in 0..100 {
                    cache.put(&format!("k{i}"), &i.to_string(), 0);
                }
            });
            for _ in 0..4 {
                s.spawn(|| {
                    for i in 0..100 {
                        // a reader sees either nothing yet or the right value, never garbage
                        if let Some(v) = cache.get(&format!("k{i}"), 0) {
                            assert_eq!(v, i.to_string());
                        }
                    }
                });
            }
        });
        assert_eq!(cache.len(), 100);
    }
}
