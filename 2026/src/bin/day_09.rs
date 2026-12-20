use std::collections::VecDeque;

use rust_utils::read_files::read_grid;

// Which sides a trace connects, in the order left, top, right, bottom.
type Sides = [bool; 4];

// The rules live here: each shape, the sides it connects, and its base print time.
const SHAPES: [(char, Sides, i64); 6] = [
    ('|', [false, true, false, true], 2),
    ('-', [true, false, true, false], 3),
    ('F', [false, false, true, true], 5),
    ('7', [true, false, false, true], 7),
    ('L', [false, true, true, false], 11),
    ('J', [true, true, false, false], 13),
];

// Step to the neighbour on each side, same order as `Sides`. The side facing back is `(side + 2) % 4`.
const DIRS: [(isize, isize); 4] = [(0, -1), (-1, 0), (0, 1), (1, 0)];

fn shape(ch: char) -> (Sides, i64) {
    let (_, sides, time) = SHAPES.iter().find(|s| s.0 == ch).unwrap();
    (*sides, *time)
}

// The neighbour on `side`, or None past the board edge.
fn neighbour(grid: &[Vec<char>], i: usize, j: usize, side: usize) -> Option<(usize, usize)> {
    let (di, dj) = DIRS[side];
    let (ni, nj) = (i.checked_add_signed(di)?, j.checked_add_signed(dj)?);
    (ni < grid.len() && nj < grid[0].len()).then_some((ni, nj))
}

// What the neighbour on `side` says about that side: must connect, must not, or no opinion yet.
fn requirement(grid: &[Vec<char>], i: usize, j: usize, side: usize) -> Option<bool> {
    match neighbour(grid, i, j, side).map(|(ni, nj)| grid[ni][nj]) {
        None | Some('#') => Some(false), // board edge or obstruction
        Some('.') => None,               // not deduced yet
        Some(ch) => Some(shape(ch).0[(side + 2) % 4]), // does it connect back towards us?
    }
}

fn part1(input: &[Vec<char>]) -> i64 {
    let mut grid = input.to_vec();
    let mut queue: VecDeque<(usize, usize)> = (0..grid.len())
        .flat_map(|i| (0..grid[0].len()).map(move |j| (i, j)))
        .filter(|&(i, j)| grid[i][j] == '.')
        .collect();

    while let Some((i, j)) = queue.pop_front() {
        if grid[i][j] != '.' {
            continue; // deduced since it was queued
        }
        let need: [Option<bool>; 4] = std::array::from_fn(|side| requirement(&grid, i, j, side));
        // A shape fits if it agrees with every side that has a requirement.
        let fits: Vec<char> = SHAPES
            .iter()
            .filter(|(_, sides, _)| (0..4).all(|s| need[s].is_none_or(|n| sides[s] == n)))
            .map(|&(ch, _, _)| ch)
            .collect();
        if let [ch] = fits[..] {
            grid[i][j] = ch;
            // Its neighbours just learned one more side: look at the undeduced ones again.
            queue.extend(
                (0..4)
                    .filter_map(|side| neighbour(&grid, i, j, side))
                    .filter(|&(ni, nj)| grid[ni][nj] == '.'),
            );
        }
    }

    // Print time of every known trace: base × (1 + row + 1000 × column).
    grid.iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().enumerate().map(move |(j, &ch)| (i, j, ch)))
        .filter(|&(_, _, ch)| ch != '.' && ch != '#')
        .map(|(i, j, ch)| shape(ch).1 * (1 + i as i64 + 1000 * j as i64))
        .sum()
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> i64) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let grid = read_grid("2026/inputs/day_09.txt");
    timed("part1", || part1(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&read_grid("2026/inputs/day_09_test.txt")), 1853455);
    }
}
