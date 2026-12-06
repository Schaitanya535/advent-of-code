use rust_utils::read_files::read_ints;
use std::collections::HashMap;

fn get_sorted_ids(ids: &[i32]) -> Vec<i32> {
    let mut map = HashMap::new();
    for &id in ids.iter() {
        *map.entry(id).or_insert(0) += 1
    }
    let mut freq: Vec<(i32, i32)> = map.into_iter().map(|(x, y)| (y, x)).collect();
    freq.sort();
    let sorted_ids: Vec<i32> = freq.into_iter().map(|(_, y)| y).collect();
    sorted_ids
}

fn part2(ids: &[i32], n: usize) -> i32 {
    let sored_ids = get_sorted_ids(ids);
    sored_ids.into_iter().take(n).product()
}

fn part1(ids: &[i32], n: usize) -> i32 {
    let sored_ids = get_sorted_ids(ids);
    sored_ids.into_iter().rev().take(n).product()
}

fn main() {
    let ids = read_ints("2026/inputs/day_01.txt");
    println!("Part 1: {}", part1(&ids, 3));
    println!("Part 2: {}", part2(&ids, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&read_ints("2026/inputs/day_01_test.txt"), 3), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&read_ints("2026/inputs/day_01_test.txt"), 3), 193050);
    }
}
