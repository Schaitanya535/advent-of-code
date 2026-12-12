use std::path::{Path, PathBuf};
use std::{char, fs};

/// Resolves a repo-root-relative path like "2026/inputs/day_01.txt",
/// so callers work from any directory (cargo run, cargo test, ...).
fn from_repo_root(path: &str) -> PathBuf {
    // CARGO_MANIFEST_DIR is this crate's folder (rust_utils/); its parent is the repo root.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(path)
}

pub fn read_file(path: &str) -> String {
    let full = from_repo_root(path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {}: {e}", full.display()))
}

pub fn read_lines(path: &str) -> Vec<String> {
    read_file(path).lines().map(String::from).collect()
}

pub fn read_ints(path: &str) -> Vec<i32> {
    read_file(path)
        .lines()
        .map(|s| s.parse().unwrap())
        .collect()
}

pub fn read_grid(path: &str) -> Vec<Vec<char>> {
    read_file(path)
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}
