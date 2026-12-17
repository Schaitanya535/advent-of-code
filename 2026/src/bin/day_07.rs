use std::collections::HashMap;

use rust_utils::{point::Point, read_files::read_lines};

type Id = String;
type Offset = Point<i64>; // a vector (+17,-161), not a single distance

// What a location is defined as. Its name is not part of it: locations live in a
// HashMap<Id, Location>, keyed by name, because lines refer to each other by name.
enum Location {
    At(Point<i64>),
    From { from: Id, offset: Offset },
    Between(Id, Id),
}

// "10606,13707" or "+17,-161" → a point. parse accepts a leading '+'.
fn parse_point(s: &str) -> Point<i64> {
    let (x, y) = s.split_once(',').unwrap();
    Point::new(x.parse().unwrap(), y.parse().unwrap())
}

impl Location {
    // Each branch tests for its own phrase and cuts it off in one step, so a line can only
    // reach the branch that understands it.
    fn from_input(line: &str) -> (Id, Self) {
        let (id, rest) = line.split_once(" is ").unwrap();
        let location = if let Some(p) = rest.strip_prefix("at ") {
            Location::At(parse_point(p)) // "10606,13707"
        } else if let Some(p) = rest.strip_prefix("between ") {
            let (a, b) = p.split_once(" and ").unwrap(); // "F and C"
            Location::Between(a.to_string(), b.to_string())
        } else {
            let (offset, from) = rest.split_once(" from ").unwrap(); // "+17,-161 from A"
            Location::From {
                from: from.to_string(),
                offset: parse_point(offset),
            }
        };
        (id.to_string(), location)
    }
}


// DFS from `id` back to the locations it depends on. The memo makes each location a single
// computation: a `Between` reaches shared ancestors through both sides.
fn get_location(
    id: &str,
    map: &HashMap<Id, Location>,
    memo: &mut HashMap<Id, Point<i64>>,
) -> Point<i64> {
    if let Some(&p) = memo.get(id) {
        return p;
    }
    let p = match &map[id] {
        Location::At(point) => *point,
        Location::From { from, offset } => *offset + get_location(from, map, memo),
        Location::Between(a, b) => {
            let sum = get_location(a, map, memo) + get_location(b, map, memo);
            Point::new(sum.x / 2, sum.y / 2)
        }
    };
    memo.insert(id.to_string(), p);
    p
}

fn part1(lines: &[String]) -> Point<i64> {
    let location_map: HashMap<Id, Location> = lines
        .iter()
        .map(|line| Location::from_input(line))
        .collect();
    get_location("SHOVEL", &location_map, &mut HashMap::new())
}

// Every line is one linear equation over the unknown points:
//   K is at P          →  K           = P
//   K is +d from F     →  K - F       = d
//   K is between A, B  →  2K - A - B  = 0
// The left side is the same for x and y, so one matrix with a Point on the right solves both.
// Gauss-Jordan elimination turns each pinned-down name's row into `name = point`.
fn solve(lines: &[String], target: &str) -> Point<i64> {
    // One column per name, numbered in order of first appearance.
    let mut cols: HashMap<String, usize> = HashMap::new();
    let mut col = |name: &str| {
        let next = cols.len();
        *cols.entry(name.to_string()).or_insert(next)
    };
    // Each equation as (column, coefficient) terms = right-hand side.
    let equations: Vec<(Vec<(usize, f64)>, Point<f64>)> = lines
        .iter()
        .map(|line| {
            let (id, location) = Location::from_input(line);
            let k = col(&id);
            match location {
                Location::At(p) => (vec![(k, 1.0)], Point::new(p.x as f64, p.y as f64)),
                Location::From { from, offset } => (
                    vec![(k, 1.0), (col(&from), -1.0)],
                    Point::new(offset.x as f64, offset.y as f64),
                ),
                Location::Between(a, b) => (
                    vec![(k, 2.0), (col(&a), -1.0), (col(&b), -1.0)],
                    Point::new(0.0, 0.0),
                ),
            }
        })
        .collect();

    // Dense matrix `a` (row per equation, column per name) and right-hand sides `rhs`.
    let n = cols.len();
    let (mut a, mut rhs): (Vec<Vec<f64>>, Vec<Point<f64>>) = equations
        .into_iter()
        .map(|(terms, p)| {
            let mut row = vec![0.0; n];
            terms.iter().for_each(|&(c, v)| row[c] += v);
            (row, p)
        })
        .unzip();

    // Loop 1: each column. Loop 2: each other row. Loop 3: each entry of that row.
    let mut next = 0; // rows above `next` already hold a pivot
    for c in 0..n {
        // Biggest entry as pivot: dividing by a tiny number would blow up f64 rounding errors.
        let p = (next..a.len())
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .unwrap_or(next);
        if next == a.len() || a[p][c].abs() < 1e-9 {
            continue; // no equation left pins this column: a free name
        }
        a.swap(next, p);
        rhs.swap(next, p);

        // Scale the pivot row so this column's entry is 1.
        let scale = 1.0 / a[next][c];
        a[next].iter_mut().for_each(|v| *v *= scale);
        rhs[next] = rhs[next] * scale;

        // Subtract it from every other row to make this column 0 there.
        let pivot = a[next].clone();
        for r in 0..a.len() {
            let f = a[r][c];
            if r == next || f == 0.0 {
                continue;
            }
            for k in 0..n {
                a[r][k] -= f * pivot[k];
            }
            rhs[r] = rhs[r] - rhs[next] * f;
        }
        next += 1;
    }

    // The target's row now reads `target = rhs`.
    let t = cols[target];
    let row = (0..a.len()).find(|&r| a[r][t] == 1.0).expect("target is not pinned down");
    Point::new(rhs[row].x.round() as i64, rhs[row].y.round() as i64)
}

fn part2(lines: &[String]) -> Point<i64> {
    solve(lines, "X")
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> Point<i64>) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let lines = read_lines("2026/inputs/day_07.txt");

    timed("part1", || part1(&lines));
    timed("part2", || part2(&lines));
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part1_example() {
        let lines = read_lines("2026/inputs/day_07_test.txt");
        assert_eq!(part1(&lines), Point::new(10185, 13797));
    }
    // The example has no X, so check the solver finds the shovel where part 1 does.
    #[test]
    fn solve_matches_part1() {
        let lines = read_lines("2026/inputs/day_07_test.txt");
        assert_eq!(solve(&lines, "SHOVEL"), Point::new(10185, 13797));
    }
}
