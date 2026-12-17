use std::collections::{HashMap, HashSet, VecDeque};

use rust_utils::read_files::read_lines;

fn get_connections(lines: &[String]) -> HashMap<i64, HashSet<i64>> {
    let mut connections: HashMap<i64, HashSet<i64>> = HashMap::new();
    for line in lines {
        let (key, values) = line.split_once("-").unwrap();
        let key: i64 = key.parse().unwrap();
        let values: Vec<i64> = values
            .split(",")
            .map(|val| val.parse::<i64>().unwrap())
            .collect();
        connections.entry(key).or_default().extend(values.iter());
        for val in values {
            connections.entry(val).or_default().insert(key);
        }
    }
    return connections;
}

fn fill_distances(
    connections: &HashMap<i64, HashSet<i64>>,
    start_node: i64,
    distance_from_corner: &mut HashMap<i64, Vec<i64>>,
) {
    let mut q: VecDeque<i64> = VecDeque::new();
    let mut seen: HashSet<i64> = HashSet::new();
    q.push_back(start_node);
    distance_from_corner.entry(start_node).or_default().push(0);
    while let Some(node) = q.pop_front() {
        let connected = connections.get(&node).unwrap();
        let dist_node = *distance_from_corner.get(&node).unwrap().last().unwrap();
        for connected_node in connected.iter().copied() {
            if seen.insert(connected_node) {
                distance_from_corner
                    .entry(connected_node)
                    .or_default()
                    .push(dist_node + 1);
                q.push_back(connected_node);
            }
        }
    }
}

fn get_center(connections: &HashMap<i64, HashSet<i64>>, corners: &[i64]) -> Option<i64> {
    let mut distance_from_corner: HashMap<i64, Vec<i64>> = HashMap::new();
    for corner in corners.iter().copied() {
        fill_distances(connections, corner, &mut distance_from_corner);
    }

    for (key, distances) in distance_from_corner {
        let first = distances[0];
        if distances.iter().all(|&d| d == first) {
            return Some(key);
        }
    }

    return None;
}

fn get_corners(connections: &HashMap<i64, HashSet<i64>>) -> Vec<i64> {
    connections
        .iter()
        .filter(|(_, val)| val.len() == 2)
        .map(|(key, _)| *key)
        .collect()
}

fn part1(lines: &[String]) -> i64 {
    let connections = get_connections(&lines);
    let corners = get_corners(&connections);
    get_center(&connections, &corners).unwrap()
}

fn part2(lines: &[String]) -> i64 {
    todo!()
}

// Runs `f` once and prints its answer with the wall-clock time. Use `--release` for real numbers.
fn timed(name: &str, f: impl Fn() -> i64) {
    let start = std::time::Instant::now();
    let answer = f();
    println!("{name:<16} {answer:>6}  {:?}", start.elapsed());
}

fn main() {
    let lines = read_lines("2026/inputs/day_06.txt");

    timed("part1", || part1(&lines));
    // timed("part2", || part2(&lines));
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part1_example() {
        let lines = read_lines("2026/inputs/day_06_test.txt");
        assert_eq!(part1(&lines), 6);
    }
    // #[test]
    // fn part2_example() {
    //     let lines = read_lines("2026/inputs/day_06_test.txt");
    //
    //     assert_eq!(part2(&lines), 35332647);
    // }
}
