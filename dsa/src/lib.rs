//! # Rust DSA patterns
//!
//! One reusable shape per problem family, each with a classic problem and a test.
//! Every function follows the defaults in `dsa/STYLE.md`.
//!
//! Run everything:      cargo test -p dsa
//! Run one section:     cargo test -p dsa heaps

#![allow(dead_code)]

pub mod maps;
pub mod strings;
pub mod byte_strings;
pub mod arrays;
pub mod stacks;
pub mod grids;
pub mod heaps;
pub mod lists;
pub mod trees;
pub mod graphs;
pub mod dp;
pub mod backtracking;
pub mod bits;

pub mod leet_code;
