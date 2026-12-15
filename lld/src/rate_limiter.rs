//! Rate limiter: per-client token buckets in a shared map, with injected time.
//!
//! Ontology:  a limiter has many clients; each client has one bucket.
//! States:    a bucket's token count, refilled by elapsed time, capped at capacity.
//! Shared:    requests from many threads hit the same map: `Mutex<HashMap<..>>`.
//!
//! Tokens are counted in thousandths so refill stays in integers:
//! a request costs 1000; each millisecond adds `per_sec` (= per_sec tokens per second).

use std::collections::HashMap;
use std::sync::Mutex;

struct Bucket {
    milli_tokens: u64,
    last_ms: u64,
}

pub struct RateLimiter {
    capacity: u64, // burst size, in requests
    per_sec: u64,  // refill rate, in requests per second
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl RateLimiter {
    pub fn new(capacity: u64, per_sec: u64) -> Self {
        RateLimiter { capacity, per_sec, buckets: Mutex::new(HashMap::new()) }
    }

    /// True if the request is allowed (and spends a token).
    pub fn allow(&self, client: &str, now_ms: u64) -> bool {
        let mut buckets = self.buckets.lock().unwrap();
        let full = self.capacity * 1000;
        let b = buckets
            .entry(client.to_string())
            .or_insert(Bucket { milli_tokens: full, last_ms: now_ms });

        let elapsed = now_ms.saturating_sub(b.last_ms); // clocks across threads may disagree
        b.milli_tokens = (b.milli_tokens + elapsed * self.per_sec).min(full);
        b.last_ms = b.last_ms.max(now_ms);

        if b.milli_tokens >= 1000 {
            b.milli_tokens -= 1000;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn rate_limiter() {
        let rl = RateLimiter::new(2, 1); // burst of 2, then 1 per second
        assert!(rl.allow("a", 0));
        assert!(rl.allow("a", 0));
        assert!(!rl.allow("a", 0));
        assert!(rl.allow("b", 0)); // separate bucket
        assert!(!rl.allow("a", 999));
        assert!(rl.allow("a", 1000)); // one token refilled
        assert!(rl.allow("a", 5000)); // refill is capped at 2
        assert!(rl.allow("a", 5000));
        assert!(!rl.allow("a", 5000));
    }

    #[test]
    fn rate_limiter_many_threads() {
        // 10 threads x 10 requests at the same instant, capacity 20: exactly 20 pass.
        let rl = RateLimiter::new(20, 1);
        let allowed: usize = thread::scope(|s| {
            let handles: Vec<_> = (0..10)
                .map(|_| s.spawn(|| (0..10).filter(|_| rl.allow("api", 0)).count()))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).sum()
        });
        assert_eq!(allowed, 20);
    }
}
