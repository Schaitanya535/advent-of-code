use rust_utils::read_files::read_file;
use std::{char, collections::HashMap};

// fn part2(ids: &[i32], n: usize) -> i32 {
//     let sored_ids = get_sorted_ids(ids);
//     sored_ids.into_iter().take(n).product()
// }

fn part2(pattern: String, program: String) -> i32 {
    let rev_pattern: String = pattern
        .chars()
        .take(1)
        .chain(pattern[1..].chars().rev())
        .collect();
    let len = pattern.len() as i32;

    let mut map: HashMap<char, i32> = HashMap::new();
    let mut count = 0;

    for c in program.chars() {
        map.entry(c).and_modify(|c| *c += 1).or_insert(0);
    }

    let mut curr_step = 0;
    for c in rev_pattern.chars() {
        if let Some(&n) = map.get(&c) {
            count += len * n;
            let rev_idx = rev_pattern.find(c).unwrap() as i32;
            count += len - (rev_idx - curr_step);
            curr_step = rev_idx;
        }
    }
    count
}

fn part1(pattern: String, program: String) -> i32 {
    let pattern_len = pattern.len();

    let mut steps = 0;
    let mut curr_step = 0;

    for c in program.chars() {
        let c_idx = pattern.find(c).unwrap();
        if c_idx > curr_step {
            steps += c_idx - curr_step;
        } else {
            steps += c_idx + pattern_len - curr_step
        }
        curr_step = c_idx
    }

    return steps as i32;
}

fn main() {
    let program = read_file("2026/inputs/day_02.txt").trim().to_owned();
    println!(
        "Part 1: {}",
        part1("roygbv".to_owned(), program.to_string())
    );
    println!("Part 2: {}", part2("roygbv".to_owned(), program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("roygbv".to_owned(), "roygbv".to_owned()), 11);
        assert_eq!(part1("roygbv".to_owned(), "vbgyor".to_owned()), 30);
        assert_eq!(part1("roygbv".to_owned(), "vvvvvv".to_owned()), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("roygbv".to_owned(), "rybryb".to_owned()), 32);
        assert_eq!(part2("roygbv".to_owned(), "vrvbvg".to_owned()), 33);
        assert_eq!(part2("roygbv".to_owned(), "groovyyoyo".to_owned()), 55);
        assert_eq!(
            part2("roygbv".to_owned(), "roygbvroygbvroygbv".to_owned()),
            103
        );
    }
}
