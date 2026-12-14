use std::{collections::HashSet, usize};

use rust_utils::read_files::read_grid;

fn squares(i: usize, j: usize, grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    let rows = grid.len();
    let cols = grid[0].len();
    let extend = (rows - i).min(cols - j);
    for k in 1..extend {
        if grid[i + k][j] == '#' && grid[i][j + k] == '#' && grid[i + k][j + k] == '#' {
            count += 1;
        }
    }
    count
}

fn rotated_sqaures(i: usize, j: usize, grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    let rows = grid.len();
    let cols = grid[0].len();
    for k in 1..rows - i {
        for r in 0..k {
            let a = k - r;
            // left corner sits `a` columns left of j; right corner `r` columns right
            if j < a || j + r >= cols {
                continue;
            }
            if grid[i + a][j + r] == '#'          // right:  (a, b)
                && grid[i + r][j - a] == '#'      // left:   (b, -a)
                && grid[i + k][j - a + r] == '#'
            // bottom: (a+b, b-a)
            {
                count += 1;
            }
        }
    }
    count
}

// ─── Geometric view: squares as vectors ──────────────────────────────────────
//
// Points vs vectors
//   A point is a position on the grid:            p = (row, col)
//   A vector is a displacement, "how far, which way": d = (dr, dc)
//   Point - point = the vector between them:      d = q - p
//   Point + vector = the point you move to:       p + d = q
//
// A square from one side
//   Take two points p, q and call d = q - p one side of a square.
//   The side next to it, t, must be
//     (1) at a right angle to d, and
//     (2) the same length as d.
//   Then the corners are p, q = p + d, p + t, and p + d + t = q + t.
//   (d then t, or t then d, lands on the same corner: the parallelogram rule.)
//
// Turning a vector 90°: swap the components, negate one
//   t = (dc, -dr)
//   Why that is a right angle of the same length:
//     right angle:  d · t = dr*dc + dc*(-dr) = 0    (dot product 0 ⇔ perpendicular)
//     same length:  |t|² = dc² + dr² = |d|²
//   It is the 90° rotation matrix applied to d:
//     [ 0  1 ] [dr]   [ dc]
//     [-1  0 ] [dc] = [-dr]
//   Rows grow downward, so on screen this is a clockwise quarter turn:
//     right (0,1) -> down (1,0) -> left (0,-1) -> up (-1,0) -> right
//   The other turn, (-dc, dr), would find the square on the other side of p -> q.
//   It isn't needed: the reversed pair q -> p, turned the same way, finds that square.
//
// Worked on the part 2 example:
//
//          c0 c1 c2 c3 c4 c5 c6
//     r0    .  .  .  .  p  .  .      p  = (0,4)
//     r1    .  .  .  .  .  .  .      q  = (4,6)
//     r2    p' .  .  .  .  .  .      d  = q - p      = (4, 2)   p -> q
//     r3    .  .  .  .  .  .  .      t  = (dc, -dr)  = (2,-4)   d turned 90°
//     r4    .  .  .  .  .  .  q      p' = p + t      = (2,0)  ✓ in set
//     r5    .  .  .  .  .  .  .      q' = q + t      = (6,2)  ✓ in set
//     r6    .  .  q' .  .  .  .
//
//     p ──d──▶ q        sides: p→q = d, p'→q' = d,
//     │        │               p→p' = t, q→q' = t
//     t        t
//     ▼        ▼
//     p'──d──▶ q'
//
// Counting
//   Each of a square's 4 sides is found in exactly one direction: the one whose
//   clockwise turn points into the square. So every square is counted 4 times.
//
// Part 1 is the special case pr == qr
//   Then dr = 0: d = (0, dc) is horizontal and t = (dc, 0) is vertical, so the
//   square is upright. Only its 2 horizontal sides qualify (top found going right,
//   t points down; bottom found going left, t points up), so it is counted twice.

// Signed coordinates: a corner off the grid, even at a negative position, just isn't in the set.
fn points(grid: &Vec<Vec<char>>) -> HashSet<(i32, i32)> {
    let mut set = HashSet::new();
    for (i, line) in grid.iter().enumerate() {
        for (j, &ch) in line.iter().enumerate() {
            if ch == '#' {
                set.insert((i as i32, j as i32));
            }
        }
    }
    set
}

fn part1_geometric(grid: &Vec<Vec<char>>) -> i32 {
    let set = points(grid);
    let mut count = 0;
    for &(pr, pc) in &set {
        for &(qr, qc) in &set {
            if pr != qr || pc == qc {
                continue; // only horizontal sides p -> q
            }
            let (dr, dc) = (qr - pr, qc - pc); // dr is 0
            let (tr, tc) = (dc, -dr); // vertical: (dc, 0)
            if set.contains(&(pr + tr, pc + tc)) && set.contains(&(qr + tr, qc + tc)) {
                count += 1;
            }
        }
    }
    count / 2 // top side and bottom side
}

fn part2_geometric(grid: &Vec<Vec<char>>) -> i32 {
    let set = points(grid);
    let mut count = 0;
    for &(pr, pc) in &set {
        for &(qr, qc) in &set {
            if (pr, pc) == (qr, qc) {
                continue;
            }
            let (dr, dc) = (qr - pr, qc - pc);
            let (tr, tc) = (dc, -dr); // d turned 90°
            if set.contains(&(pr + tr, pc + tc)) && set.contains(&(qr + tr, qc + tc)) {
                count += 1;
            }
        }
    }
    count / 4 // once per side
}

fn part2(grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;

    for (i, line) in grid.iter().enumerate() {
        for (j, &ch) in line.iter().enumerate() {
            if ch == '#' {
                count += rotated_sqaures(i, j, &grid)
            }
        }
    }
    count
}

fn part1(grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;

    for (i, line) in grid.iter().enumerate() {
        for (j, &ch) in line.iter().enumerate() {
            if ch == '#' {
                count += squares(i, j, &grid)
            }
        }
    }
    count
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> i32) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let grid = read_grid("2026/inputs/day_03.txt");
    timed("part1", || part1(&grid));
    timed("part1_geometric", || part1_geometric(&grid));
    timed("part2", || part2(&grid));
    timed("part2_geometric", || part2_geometric(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(
                &"#...#\n\
                 .....\n\
                 .....\n\
                 .....\n\
                 #...#"
                    .lines()
                    .map(|line| line.chars().collect())
                    .collect()
            ),
            1
        );

        assert_eq!(
            part1(
                &"#.###\n\
                 .##.#\n\
                 ##.##\n\
                 .#.#.\n\
                 .##.#"
                    .lines()
                    .map(|line| line.chars().collect())
                    .collect()
            ),
            1
        );

        assert_eq!(
            part1(
                &"#.###\n\
                 .##.#\n\
                 ##.##\n\
                 .#.#.\n\
                 .##.#"
                    .lines()
                    .map(|line| line.chars().collect())
                    .collect()
            ),
            1
        );

        assert_eq!(
            part1(
                &"#####\n\
                 #####\n\
                 #####\n\
                 #####\n\
                 #####"
                    .lines()
                    .map(|line| line.chars().collect())
                    .collect()
            ),
            30
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(
                &"....#..\n\
                .......\n\
                #......\n\
                .......\n\
                ......#\n\
                .......\n\
                ..#...."
                    .lines()
                    .map(|line| line.chars().collect())
                    .collect()
            ),
            1
        );
    }
    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2("roygbv".to_owned(), "rybryb".to_owned()), 32);
    //     assert_eq!(part2("roygbv".to_owned(), "vrvbvg".to_owned()), 33);
    //     assert_eq!(part2("roygbv".to_owned(), "groovyyoyo".to_owned()), 55);
    //     assert_eq!(
    //         part2("roygbv".to_owned(), "roygbvroygbvroygbv".to_owned()),
    //         103
    //     );
    // }
}
