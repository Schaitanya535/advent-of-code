//! Multithreading building blocks, one function or type per pattern.
//!
//! 1. spawn + join                 threads that return values
//! 2. scoped threads               threads that borrow local data (no Arc, no clone)
//! 3. Arc<Mutex<T>>                shared mutable state
//! 4. atomics                      a counter and a stop flag without a lock
//! 5. RwLock                       many readers or one writer
//! 6. channels                     many producers, one consumer; shutdown by dropping senders
//! 7. worker pool                  a job queue shared by N threads
//! 8. Condvar                      a bounded blocking queue (wait until there is room / data)
//! 9. turn-taking                  two threads alternating (LeetCode 1115 "FooBar")

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread;

// ── 1. spawn + join ────────────────────────────────────────────────────────────────────

/// `thread::spawn` needs owned data (`'static`), so each thread gets its own copy of its
/// chunk via `move`. `join()` waits and hands back the closure's return value.
pub fn parallel_sum(v: &[i64], parts: usize) -> i64 {
    let size = v.len().div_ceil(parts).max(1);
    let mut handles = Vec::new();
    for chunk in v.chunks(size) {
        let chunk = chunk.to_vec();
        handles.push(thread::spawn(move || chunk.iter().sum::<i64>()));
    }
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

// ── 2. scoped threads ──────────────────────────────────────────────────────────────────

/// `thread::scope` threads may borrow from the caller, because the scope joins them all
/// before it returns. The default when the threads don't need to outlive the function.
pub fn parallel_sum_scoped(v: &[i64], parts: usize) -> i64 {
    let size = v.len().div_ceil(parts).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = v
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<i64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

// ── 3. Arc<Mutex<T>> ───────────────────────────────────────────────────────────────────

/// Arc = shared ownership across threads; Mutex = one writer at a time.
/// Clone the Arc once per thread, before the `move`.
pub fn shared_counter(threads: usize, per_thread: usize) -> usize {
    let count = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..threads {
        let count = Arc::clone(&count);
        handles.push(thread::spawn(move || {
            for _ in 0..per_thread {
                *count.lock().unwrap() += 1; // the guard unlocks at the end of this statement
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *count.lock().unwrap()
}

// ── 4. atomics ─────────────────────────────────────────────────────────────────────────

/// A plain counter or flag doesn't need a Mutex. `Ordering::SeqCst` is the safe default;
/// `Relaxed` is enough for a counter nobody reads until every thread has joined.
pub fn atomic_counter(threads: usize, per_thread: usize) -> usize {
    let count = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                for _ in 0..per_thread {
                    count.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    count.load(Ordering::SeqCst)
}

/// A stop flag: workers loop until another thread sets it. Returns the work done.
pub fn run_until_stopped(workers: usize, stop_after: usize) -> usize {
    let stop = AtomicBool::new(false);
    let done = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                while !stop.load(Ordering::SeqCst) {
                    if done.fetch_add(1, Ordering::SeqCst) + 1 >= stop_after {
                        stop.store(true, Ordering::SeqCst);
                    }
                }
            });
        }
    });
    done.load(Ordering::SeqCst)
}

// ── 5. RwLock ──────────────────────────────────────────────────────────────────────────

/// Read-mostly shared state: `read()` lets many threads in at once, `write()` one.
#[derive(Default)]
pub struct Config {
    values: RwLock<HashMap<String, String>>,
}

impl Config {
    pub fn get(&self, key: &str) -> Option<String> {
        self.values.read().unwrap().get(key).cloned()
    }

    pub fn set(&self, key: &str, value: &str) {
        self.values.write().unwrap().insert(key.to_string(), value.to_string());
    }
}

// ── 6. channels ────────────────────────────────────────────────────────────────────────

/// Many producers, one consumer. Each producer gets a clone of the Sender. The consumer's
/// `for v in rx` ends once every Sender is dropped — including the original `tx`.
/// (`mpsc::sync_channel(n)` is the bounded version: `send` blocks while n items wait.)
pub fn producers_consumer(producers: usize, each: usize) -> Vec<usize> {
    let (tx, rx) = mpsc::channel();
    for p in 0..producers {
        let tx = tx.clone();
        thread::spawn(move || {
            for i in 0..each {
                tx.send(p * each + i).unwrap();
            }
        });
    }
    drop(tx); // without this, the loop below waits forever
    let mut got: Vec<usize> = rx.into_iter().collect();
    got.sort();
    got
}

// ── 7. worker pool ─────────────────────────────────────────────────────────────────────

type Job = Box<dyn FnOnce() + Send + 'static>;

/// N workers share one Receiver (an mpsc Receiver has one owner, hence Arc<Mutex<..>>).
/// Dropping the pool drops the Sender; every worker's `recv()` then fails and it exits.
pub struct ThreadPool {
    tx: Option<mpsc::Sender<Job>>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let mut workers = Vec::new();
        for _ in 0..size {
            let rx = Arc::clone(&rx);
            workers.push(thread::spawn(move || {
                loop {
                    // The lock is released at the end of this `let`, before the job runs.
                    // (`while let Ok(job) = rx.lock().unwrap().recv()` would hold it during
                    // the job and serialise the whole pool.)
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(job) => job(),
                        Err(_) => break, // the Sender is gone: shut down
                    }
                }
            }));
        }
        ThreadPool { tx: Some(tx), workers }
    }

    pub fn execute(&self, f: impl FnOnce() + Send + 'static) {
        self.tx.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.tx.take()); // close the queue
        for w in self.workers.drain(..) {
            w.join().unwrap(); // let queued jobs finish
        }
    }
}

// ── 8. Condvar: bounded blocking queue ─────────────────────────────────────────────────

/// `push` waits while full, `pop` waits while empty. A Condvar is always paired with the
/// Mutex guarding the condition, and waited on in a `while` loop: a thread can wake up
/// without the condition having changed.
pub struct BoundedQueue<T> {
    items: Mutex<VecDeque<T>>,
    cap: usize,
    not_empty: Condvar,
    not_full: Condvar,
}

impl<T> BoundedQueue<T> {
    pub fn new(cap: usize) -> Self {
        BoundedQueue { items: Mutex::new(VecDeque::new()), cap, not_empty: Condvar::new(), not_full: Condvar::new() }
    }

    pub fn push(&self, x: T) {
        let mut q = self.items.lock().unwrap();
        while q.len() == self.cap {
            q = self.not_full.wait(q).unwrap(); // releases the lock while waiting
        }
        q.push_back(x);
        self.not_empty.notify_one();
    }

    pub fn pop(&self) -> T {
        let mut q = self.items.lock().unwrap();
        while q.is_empty() {
            q = self.not_empty.wait(q).unwrap();
        }
        let x = q.pop_front().unwrap();
        self.not_full.notify_one();
        x
    }
}

// ── 9. turn-taking ─────────────────────────────────────────────────────────────────────

/// Two threads print "foo" and "bar" alternately, n times each.
/// Shared state = whose turn it is (+ the output); each thread waits for its turn,
/// acts, flips the turn, and wakes the other.
pub fn foo_bar(n: usize) -> String {
    let state = (Mutex::new((true, String::new())), Condvar::new()); // (foo's turn?, output)
    thread::scope(|s| {
        for (word, my_turn) in [("foo", true), ("bar", false)] {
            let (lock, cv) = &state;
            s.spawn(move || {
                for _ in 0..n {
                    let mut g = lock.lock().unwrap();
                    while g.0 != my_turn {
                        g = cv.wait(g).unwrap();
                    }
                    g.1.push_str(word);
                    g.0 = !my_turn;
                    cv.notify_all();
                }
            });
        }
    });
    let (lock, _) = state;
    lock.into_inner().unwrap().1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrency_spawn_and_scope() {
        let v: Vec<i64> = (1..=100).collect();
        assert_eq!(parallel_sum(&v, 4), 5050);
        assert_eq!(parallel_sum_scoped(&v, 3), 5050);
    }

    #[test]
    fn concurrency_counters() {
        assert_eq!(shared_counter(8, 1000), 8000);
        assert_eq!(atomic_counter(8, 1000), 8000);
        assert!(run_until_stopped(4, 1000) >= 1000);
    }

    #[test]
    fn concurrency_rwlock() {
        let cfg = Config::default();
        cfg.set("mode", "fast");
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| assert_eq!(cfg.get("mode"), Some("fast".to_string())));
            }
        });
        assert_eq!(cfg.get("missing"), None);
    }

    #[test]
    fn concurrency_channels() {
        let got = producers_consumer(3, 4);
        assert_eq!(got, (0..12).collect::<Vec<_>>());
    }

    #[test]
    fn concurrency_pool() {
        let done = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel();
        {
            let pool = ThreadPool::new(4);
            for i in 0..100 {
                let done = Arc::clone(&done);
                let tx = tx.clone();
                pool.execute(move || {
                    done.fetch_add(1, Ordering::SeqCst);
                    tx.send(i * i).unwrap();
                });
            }
        } // pool dropped here: waits for every job
        drop(tx);
        assert_eq!(done.load(Ordering::SeqCst), 100);
        let total: usize = rx.into_iter().sum();
        assert_eq!(total, (0..100).map(|i| i * i).sum());
    }

    #[test]
    fn concurrency_bounded_queue() {
        let q = BoundedQueue::new(2);
        let total: i64 = thread::scope(|s| {
            s.spawn(|| {
                for i in 1..=100 {
                    q.push(i);
                }
            });
            let consumer = s.spawn(|| (0..100).map(|_| q.pop()).sum());
            consumer.join().unwrap()
        });
        assert_eq!(total, 5050);
    }

    #[test]
    fn concurrency_turns() {
        assert_eq!(foo_bar(3), "foobarfoobarfoobar");
    }
}
