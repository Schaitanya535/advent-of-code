use std::{collections::HashSet, i64};

use rust_utils::read_files::read_file;

type Operation = (OPS, Option<i64>, Option<i64>);
#[derive(Clone, Copy)]
enum OPS {
    APPEND,
    OCT,
    MUL,
    DIV,
    BKSP,
    REP,
}

fn get_op(op: &str) -> Operation {
    //define all the operations taht's possible.

    if op.contains('*') {
        return (
            OPS::MUL,
            op.trim_start_matches("[*")
                .trim_end_matches("]")
                .to_owned()
                .parse::<i64>()
                .ok(),
            None,
        );
    } else if op.contains("/") {
        return (
            OPS::DIV,
            op.trim_start_matches("[/")
                .trim_end_matches("]")
                .to_owned()
                .parse::<i64>()
                .ok(),
            None,
        );
    } else if op.contains("bksp") {
        return (OPS::BKSP, None, None);
    } else if op.contains("oct") {
        return (OPS::OCT, None, None);
    } else if op.len() == 3 {
        return (
            OPS::APPEND,
            op.trim_start_matches("[")
                .trim_end_matches("]")
                .to_owned()
                .parse::<i64>()
                .ok(),
            None,
        );
    } else {
        let op = op.trim_end_matches("]").trim_start_matches("[").to_owned();
        let (first, last) = op.split_once("->").unwrap();
        return (
            OPS::REP,
            first.to_owned().parse::<i64>().ok(),
            last.to_owned().parse::<i64>().ok(),
        );
    }
}

fn apply_op(operand: i64, op: Operation) -> i64 {
    match op {
        (OPS::APPEND, Some(d), _) => format!("{operand}{d}").parse().unwrap(),
        (OPS::MUL, Some(k), _) => operand * k,
        (OPS::DIV, Some(k), _) => operand / k,
        (OPS::BKSP, _, _) => operand / 10, // dropping the last digit is integer division by 10
        (OPS::OCT, _, _) => format!("{operand:o}").parse().unwrap(), // base-8 digits, read back as decimal
        (OPS::REP, Some(from), Some(to)) => operand
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        _ => panic!("operation is missing its number"),
    }
}

// Every value reachable in at most `presses` presses, starting from 0.
// Each round applies every button to every value seen so far; the set keeps each number once.
fn reachable(ops: &[Operation], presses: usize) -> HashSet<i64> {
    let mut seen = HashSet::from([0]);
    for _ in 0..presses {
        // Can't insert into `seen` while iterating it: collect the round first, then extend.
        let next: Vec<i64> = seen
            .iter()
            .flat_map(|&x| ops.iter().map(move |&op| apply_op(x, op)))
            .collect();
        seen.extend(next);
    }
    seen
}

// Every value of at most `digits` digits reachable with any number of presses, starting from 0.
// BFS to a fixed point: only values new in the last round (the frontier) are expanded, and a
// value with too many digits is dropped, so the set is bounded and the loop ends.
fn all_reachable_nums_under_ndigits(ops: &[Operation], digits: usize) -> HashSet<i64> {
    let limit = 10_i64.pow(digits as u32); // numbers below this have at most `digits` digits
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for x in frontier.iter().copied() {
            for op in ops.iter().copied() {
                let y = apply_op(x, op);
                if y < limit && seen.insert(y) {
                    next.push(y); // insert returns true only the first time y is seen
                }
            }
        }
        frontier = next;
    }
    seen
}

fn part1(line: &str) -> i64 {
    let ops: Vec<Operation> = line.split_whitespace().map(get_op).collect();
    reachable(&ops, 3).iter().sum()
}

fn part2(line: &str) -> i64 {
    let ops: Vec<Operation> = line.split_whitespace().map(get_op).collect();
    all_reachable_nums_under_ndigits(&ops, 4).iter().sum()
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> i64) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let line = read_file("2026/inputs/day_05.txt");

    timed("part1", || part1(&line));
    timed("part2", || part2(&line));
}

#[cfg(test)]
mod tests {
    use rust_utils::read_files::read_file;

    use super::*;

    #[test]
    fn part1_example() {
        let line = read_file("2026/inputs/day_05_test.txt");

        assert_eq!(part1(&line), 4268);
    }

    #[test]
    fn part2_example() {
        let line = read_file("2026/inputs/day_05_test.txt");

        assert_eq!(part2(&line), 35332647);
    }
}
