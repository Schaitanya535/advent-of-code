//! Task scheduler: a priority queue drained by a pool of workers.
//!
//! Ontology:  a scheduler has many pending jobs; a job has a priority and an arrival order.
//! States:    the queue is Open or Closed; workers wait while it is open and empty,
//!            and exit once it is closed and empty.
//! Policy:    highest priority first, oldest first among equals:
//!            heap key = (priority, Reverse(seq)).
//! Shared:    `Mutex<Inner>` + a `Condvar` that wakes a worker when a job arrives or the
//!            queue closes.
//!
//! Jobs are closures, which can't be compared, so the heap holds only the key and the
//! closure waits in a map under its `seq`.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::{Condvar, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

#[derive(Default)]
struct Inner {
    heap: BinaryHeap<(u32, Reverse<u64>)>,
    jobs: HashMap<u64, Job>,
    next_seq: u64,
    closed: bool,
}

#[derive(Default)]
pub struct Scheduler {
    inner: Mutex<Inner>,
    ready: Condvar,
}

impl Scheduler {
    pub fn submit(&self, priority: u32, job: impl FnOnce() + Send + 'static) {
        let mut g = self.inner.lock().unwrap();
        let seq = g.next_seq;
        g.next_seq += 1;
        g.heap.push((priority, Reverse(seq)));
        g.jobs.insert(seq, Box::new(job));
        self.ready.notify_one();
    }

    /// No more jobs will come; workers finish what is queued, then exit.
    pub fn close(&self) {
        self.inner.lock().unwrap().closed = true;
        self.ready.notify_all();
    }

    /// Block until a job is ready (Some) or the queue is closed and empty (None).
    fn next(&self) -> Option<Job> {
        let mut g = self.inner.lock().unwrap();
        loop {
            if let Some((_, Reverse(seq))) = g.heap.pop() {
                return g.jobs.remove(&seq);
            }
            if g.closed {
                return None;
            }
            g = self.ready.wait(g).unwrap();
        }
    }

    /// Run `workers` threads until the queue is closed and drained.
    /// `next()` returns the job with the lock already released, so jobs run in parallel.
    pub fn run(&self, workers: usize) {
        thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    while let Some(job) = self.next() {
                        job();
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    #[test]
    fn task_scheduler_order() {
        let sched = Scheduler::default();
        let log = Arc::new(Mutex::new(Vec::new()));
        for (priority, name) in [(1, "low"), (5, "high-a"), (3, "mid"), (5, "high-b")] {
            let log = Arc::clone(&log);
            sched.submit(priority, move || log.lock().unwrap().push(name));
        }
        sched.close();
        sched.run(1); // one worker: jobs run in exact priority order
        assert_eq!(*log.lock().unwrap(), vec!["high-a", "high-b", "mid", "low"]);
    }

    #[test]
    fn task_scheduler_pool() {
        // A producer submits while 4 workers drain; nothing is lost, nothing runs twice.
        let sched = Scheduler::default();
        let done = Arc::new(AtomicUsize::new(0));
        thread::scope(|s| {
            s.spawn(|| {
                for i in 0..200 {
                    let done = Arc::clone(&done);
                    sched.submit(i % 7, move || {
                        done.fetch_add(1, Ordering::SeqCst);
                    });
                }
                sched.close();
            });
            s.spawn(|| sched.run(4));
        });
        assert_eq!(done.load(Ordering::SeqCst), 200);
    }
}
