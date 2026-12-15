//! # LLD in Rust
//!
//! One design per file, each following the recipe in `lld/GUIDE.md`:
//! ontology (what exists), state machine (how it changes), shared state (who changes it).
//!
//! Run everything:      cargo test -p lld
//! Run one design:      cargo test -p lld elevator

pub mod bank;
pub mod concurrency;
pub mod elevator;
pub mod parking_lot;
pub mod pub_sub;
pub mod rate_limiter;
pub mod seat_booking;
pub mod task_scheduler;
pub mod ttl_cache;
pub mod vending_machine;
