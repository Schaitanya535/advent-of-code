use rust_utils::read_files::{read_grid, read_lines};

// fn part2(grid: &Vec<Vec<char>>) -> i32 {
//     let mut count = 0;
//
//     count
// }
//
//

fn does_satisty(pat: &Vec<char>, inst_rep: &Vec<char>) -> bool {
    for i in 0..pat.len() {
        if pat[i] == '?' {
            continue;
        }
        if pat[i] != inst_rep[i] {
            return false;
        };
    }
    return true;
}

fn get_permuatations(instructions: &Vec<char>, inst_size: usize) -> Vec<Vec<char>> {
    if inst_size == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for (i, &first) in instructions.iter().enumerate() {
        let mut rest = instructions.clone();
        rest.remove(i);
        for tail in get_permuatations(&rest, inst_size - 1) {
            let mut perm = vec![first];
            perm.extend(tail);
            out.push(perm);
        }
    }
    out
}

fn get_num_instrcutions_no_repeats(pattern: &Vec<char>) -> Option<i32> {
    //this is giving wrong answer, as we don't take caore the patterns like ?oog where "goo" is hte
    //pattern expected, but we don't do it.
    let instructions: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let total_len = instructions.len();
    let pat_len = pattern.len();

    for inst_size in 1..=pat_len.min(total_len) {
        let permutations = get_permuatations(&instructions, inst_size);
        let repeat = (pat_len / inst_size) + 1;
        for permuation in permutations {
            let inst_rep: Vec<char> = permuation
                .repeat(repeat)
                .into_iter()
                .take(pat_len)
                .collect();

            if does_satisty(pattern, &inst_rep) {
                return Some(inst_size as i32);
            }
        }
    }

    return None;
}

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
