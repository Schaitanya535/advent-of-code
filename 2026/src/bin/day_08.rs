use rust_utils::read_files::read_file;

struct PasswordBuilder {
    seed: String,
    start: usize, // 0-based: the puzzle's 1-based position is converted once, here
    len: usize,
}

impl PasswordBuilder {
    // "Seed: abcde" / "Password start: 60" / "Password length: 8"
    fn parse_from_input(input: &str) -> Self {
        let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
        let seed = values.next().unwrap().to_string();
        let start = values.next().unwrap().parse::<usize>().unwrap() - 1;
        let len = values.next().unwrap().parse().unwrap();
        PasswordBuilder { seed, start, len }
    }
}

// Step k appends s[k..=2k] reversed, until the string reaches the password's end.
fn part1(input: &PasswordBuilder) -> String {
    let end = input.start + input.len;
    let mut s = input.seed.clone();
    let mut k = 0;
    while s.len() < end {
        // Collect first: `s` can't be read and appended to in the same expression.
        let block: String = s[k..=2 * k].chars().rev().collect();
        s.push_str(&block);
        k += 1;
    }
    s[input.start..end].to_string()
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> String) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let input = PasswordBuilder::parse_from_input(&read_file("2026/inputs/day_08.txt"));
    timed("part1", || part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = PasswordBuilder::parse_from_input(&read_file("2026/inputs/day_08_test.txt"));
        assert_eq!(part1(&input), "dceacbed");
    }
}
