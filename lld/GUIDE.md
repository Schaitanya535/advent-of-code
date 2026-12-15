# LLD in Rust

Every design is two things: **what exists** (an ontology) and **how it changes** (a state
machine). Concurrency is the part where many actors change the same state, so it gets its
own step. Worked designs are in `src/`, one file each; run them with `cargo test -p lld`.

## The recipe

### 1. Ontology: what exists

Name the things and the relations between them, with cardinality, before any code:
"a lot has many spots; a spot holds 0 or 1 ticket; a ticket names 1 vehicle".

| Concept                              | Rust |
|--------------------------------------|------|
| an entity                            | `struct` |
| an entity's identity                 | a newtype: `struct SpotId(usize)` |
| one-to-many                          | the owner holds `Vec<T>` or `HashMap<Id, T>` |
| one entity pointing at another       | store its **id**, never a `&` reference |
| a closed set of kinds (sizes, states)| `enum` |
| behaviour that can be swapped        | `trait` (allocation, scheduling, pricing) |

Pointing by id is the arena pattern from `dsa/src/lists.rs`. It removes lifetimes from the
design entirely: everything is owned in one place and looked up by id.

### 2. State machine: how it changes

- Every entity with a lifecycle gets `enum State`.
- Every change goes through one function: `fn handle(&mut self, event: Event) -> Result<Output, Error>`.
- Inside it, `match (self.state, event)`. The compiler forces every (state, event) pair to
  be handled; an invalid pair returns `Err`.
- A policy (which of several valid transitions to take: which spot, which floor next) is a
  trait or a plain function called from inside the transition.

### 3. Shared state: who changes it at the same time

| Situation                                           | Use |
|-----------------------------------------------------|-----|
| short operations on one shared struct               | `Mutex<Inner>` inside the type; methods take `&self`; share it with `Arc` |
| mostly reads                                        | `RwLock<Inner>` |
| a loop that owns the state over time (elevator, scheduler) | an **actor**: one thread owns the state, others send `enum Command` over a channel |
| an answer back from an actor                        | put a `Sender` inside the command; the actor replies on it |
| fan-out to many listeners                           | one channel per subscriber |
| wait until something happens                        | `recv()` on a channel (or `Condvar` with the `Mutex`) |

### 4. Small rules

- Pass time in (`now: u64`) instead of reading the clock: tests stay instant and exact.
- Errors are an `enum Error`; operations return `Result<T, Error>`.
- Money and time are integers (cents, milliseconds).

## Concurrency vocabulary

| Word | Does |
|------|------|
| `thread::spawn(move \|\| ..)` | run a closure on a new thread; `move` hands it ownership |
| `handle.join().unwrap()` | wait for a thread and take its return value |
| `thread::scope(\|s\| ..)` | threads that may borrow local variables; all joined at the end |
| `Arc::new(x)` / `Arc::clone(&a)` | share ownership across threads |
| `Mutex::new(x)` / `m.lock().unwrap()` | one thread at a time; the guard unlocks when dropped |
| `RwLock`: `read()` / `write()` | many readers or one writer |
| `mpsc::channel()` | `(Sender, Receiver)` |
| `tx.send(v)` / `tx.clone()` | send; another producer |
| `rx.recv()` / `for v in rx` | receive one; receive until every sender is dropped |

## Pitfalls

| Symptom | Cause | Fix |
|---------|-------|-----|
| deadlock | two locks taken in different orders | always lock in one order (e.g. by id) |
| deadlock or slowness | holding a lock while sending, waiting, or calling out | keep the guard short: a `{ }` block or `drop(guard)` |
| `cannot borrow` two fields through a `MutexGuard` | the guard is one borrow | `let inner = &mut *guard;` then use `inner.a` and `inner.b` |
| `Rc` / `RefCell` "cannot be sent between threads" | they are single-threaded | `Arc` / `Mutex` |
| `dyn Trait cannot be shared between threads` | trait object inside shared state | `Box<dyn Trait + Send + Sync>` |
| closure "may outlive the current function" | `thread::spawn` without `move` | `move \|\| ..`, cloning the `Arc` / `Sender` first |
| a `for v in rx` loop never ends | a `Sender` is still alive somewhere | drop every sender (including the original `tx`) |

## The designs

| File | Shows |
|------|-------|
| `vending_machine.rs` | a pure state machine: `match (state, event)` with every pair handled |
| `parking_lot.rs` | ontology with ids, a swappable policy trait, `Mutex` + `Arc` across threads |
| `elevator.rs` | a state machine driven by an actor thread, commands and replies over channels |
| `rate_limiter.rs` | per-client token buckets in a shared map, injected time |
| `pub_sub.rs` | fan-out with one channel per subscriber, dropping dead subscribers |
| `bank.rs` | one lock per account, two locks per transfer, lock ordering against deadlock |
| `seat_booking.rs` | many users racing for one seat; all-or-nothing multi-seat holds; expiry by timestamp |
| `task_scheduler.rs` | priority queue + `Condvar` drained by a worker pool; close-then-drain shutdown |
| `ttl_cache.rs` | read-mostly state behind `RwLock`; expiry read lazily, purged on demand |
| `concurrency.rs` | the building blocks alone: spawn/join, scoped threads, `Arc<Mutex>`, atomics, `RwLock`, channels, worker pool, bounded blocking queue (`Condvar`), turn-taking |

Practice next, using the same recipe: LRU cache shared across threads, delayed job scheduler
(run at a time, `Condvar::wait_timeout`), dining philosophers, splitwise (balances as a graph),
library system, snake and ladder, chess move validation.
