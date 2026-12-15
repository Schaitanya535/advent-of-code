use rust_utils::read_files::{read_grid, read_lines};

// A cycle of length k repeats every k steps, so positions j, j+k, j+2k, ... must all be
// the same instruction. Think of the row cut into chunks of k: each chunk is one pass
// through the cycle, and "column" j of every chunk has to agree.
//
//   row ?oog, k = 3     chunks: [? o o] [g]
//                       col 0:  ?  g    -> g
//                       col 1:  o       -> o
//                       col 2:  o       -> o      cycle "goo" fits
//
// `skip(j).step_by(k)` walks column j directly, without building the chunks.
fn fits(row: &[char], k: usize) -> bool {
    (0..k).all(|j| {
        let mut known = row.iter().skip(j).step_by(k).filter(|&&c| c != '?');
        let first = known.next();
        known.all(|c| Some(c) == first) // a column of only '?' is fine
    })
}

// Smallest cycle that fits. k = row.len() always fits (every column has one cell),
// so this is only None for an empty row.
fn get_num_instrcutions(row: &Vec<char>) -> Option<i32> {
    (1..=row.len()).find(|&k| fits(row, k)).map(|k| k as i32)
}

fn part1(grid: &Vec<Vec<char>>) -> i32 {
    grid.iter().flat_map(get_num_instrcutions).sum()
}

fn part2(lines: &Vec<String>) -> i32 {
    get_num_instrcutions(&lines.join("").chars().collect()).unwrap_or_default()
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> i32) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let grid = read_grid("2026/inputs/day_04.txt");
    let lines = read_lines("2026/inputs/day_04.txt");

    timed("part1", || part1(&grid));
    timed("part2", || part2(&lines));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let grid = read_grid("2026/inputs/day_04_test.txt");
        assert_eq!(part1(&grid), 16)
    }

    #[test]
    fn part2_example() {
        let lines = read_lines("2026/inputs/day_04_test_part2.txt");
        assert_eq!(part2(&lines), 16);
    }
}
