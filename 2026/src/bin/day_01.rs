use std::fs;

fn read_input(name: &str) -> String {
    let path = format!("{}/inputs/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn part1(input: &str) -> u64 {
    let _ = input;
    0
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

fn main() {
    let input = read_input("day_01.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&read_input("day_01_test.txt")), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&read_input("day_01_test.txt")), 0);
    }
}
