use rust_utils::read_files::read_ints;

fn part1(ids: &[i32]) -> u64 {
    let _ = ids;
    0
}

fn part2(ids: &[i32]) -> u64 {
    let _ = ids;
    0
}

fn main() {
    let ids = read_ints("2026/inputs/day_01.txt");
    println!("Part 1: {}", part1(&ids));
    println!("Part 2: {}", part2(&ids));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&read_ints("2026/inputs/day_01_test.txt")), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&read_ints("2026/inputs/day_01_test.txt")), 0);
    }
}
