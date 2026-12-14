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

fn part1_simplified(grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;

    let mut set: HashSet<(usize, usize)> = HashSet::new();

    for (i, line) in grid.iter().enumerate() {
        for (j, &ch) in line.iter().enumerate() {
            if ch == '#' {
                set.insert((i, j));
            }
        }
    }
    let r = grid.len();
    let c = grid[0].len();

    for (i, j) in set.iter() {
        let min_check = (r - i).min(c - j);
        for k in 1..min_check {
            if set.contains(&(*i + k, *j))
                && set.contains(&(*i, *j + k))
                && set.contains(&(*i + k, *j + k))
            {
                count += 1
            }
        }
    }

    count
}

fn part2_simplified(grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;

    let mut set: HashSet<(usize, usize)> = HashSet::new();

    for (i, line) in grid.iter().enumerate() {
        for (j, &ch) in line.iter().enumerate() {
            if ch == '#' {
                set.insert((i, j));
            }
        }
    }
    let r = grid.len();
    let c = grid[0].len();

    for (i, j) in set.iter() {
        let min_check = (r - i).min(c - j);
        for k in 1..min_check {
            if set.contains(&(*i + k, *j))
                && set.contains(&(*i, *j + k))
                && set.contains(&(*i + k, *j + k))
            {
                count += 1
            }
        }
    }

    count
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

fn main() {
    let grid = read_grid("2026/inputs/day_03.txt");
    println!("Part 1: {}", part1(&grid));
    println!("Part 1: {}", part1_simplified(&grid));
    println!("Part 2: {}", part2(&grid));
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
