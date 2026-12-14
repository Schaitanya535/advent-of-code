// Shared helpers for AoC solutions. Use from a year crate with `use rust_utils::...;`.

pub mod point;
pub mod read_files;

#[cfg(test)]
mod tests {
    // use super::*;

    #[test]
    fn example() {
        assert_eq!(1 + 1, 2);
    }
}
