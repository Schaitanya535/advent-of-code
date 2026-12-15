//! 5. Grids: one neighbour helper, DFS, BFS, multi-source BFS

use std::collections::VecDeque;

pub const DIRS4: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// The one bounds check, written once. checked_add_signed returns None below 0.
pub fn neighbors(r: usize, c: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (dr, dc) in DIRS4.iter().copied() {
        let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) else {
            continue;
        };
        if nr < rows && nc < cols {
            out.push((nr, nc));
        }
    }
    out
}

/// Islands: iterative DFS with an explicit stack and a seen grid.
pub fn num_islands(g: &[Vec<char>]) -> usize {
    let (rows, cols) = (g.len(), g[0].len());
    let mut seen = vec![vec![false; cols]; rows];
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if g[r][c] != '1' || seen[r][c] {
                continue;
            }
            count += 1;
            seen[r][c] = true;
            let mut stack = vec![(r, c)];
            while let Some((cr, cc)) = stack.pop() {
                for (nr, nc) in neighbors(cr, cc, rows, cols) {
                    if g[nr][nc] == '1' && !seen[nr][nc] {
                        seen[nr][nc] = true; // mark when pushed, not when popped
                        stack.push((nr, nc));
                    }
                }
            }
        }
    }
    count
}

/// Shortest path in a 0/1 grid with BFS. dist doubles as the seen marker.
pub fn shortest_path(g: &[Vec<u8>], start: (usize, usize), goal: (usize, usize)) -> Option<usize> {
    let (rows, cols) = (g.len(), g[0].len());
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut q = VecDeque::new();
    dist[start.0][start.1] = 0;
    q.push_back(start);
    while let Some((r, c)) = q.pop_front() {
        if (r, c) == goal {
            return Some(dist[r][c]);
        }
        for (nr, nc) in neighbors(r, c, rows, cols) {
            if g[nr][nc] == 0 && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = dist[r][c] + 1;
                q.push_back((nr, nc));
            }
        }
    }
    None
}

/// Multi-source BFS, level by level: rotting oranges.
/// Seed the queue with every source; each `for _ in 0..q.len()` round is one minute.
pub fn oranges_rotting(g: &[Vec<u8>]) -> Option<usize> {
    let mut g = g.to_vec(); // owned copy, because the BFS rewrites cells
    let (rows, cols) = (g.len(), g[0].len());
    let mut q = VecDeque::new();
    let mut fresh = 0;
    for r in 0..rows {
        for c in 0..cols {
            match g[r][c] {
                2 => q.push_back((r, c)),
                1 => fresh += 1,
                _ => {}
            }
        }
    }
    let mut minutes = 0;
    while !q.is_empty() && fresh > 0 {
        for _ in 0..q.len() {
            let (r, c) = q.pop_front().unwrap();
            for (nr, nc) in neighbors(r, c, rows, cols) {
                if g[nr][nc] == 1 {
                    g[nr][nc] = 2;
                    fresh -= 1;
                    q.push_back((nr, nc));
                }
            }
        }
        minutes += 1;
    }
    if fresh == 0 { Some(minutes) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn grids() {
        assert_eq!(neighbors(0, 0, 3, 3), vec![(1, 0), (0, 1)]);
        assert_eq!(num_islands(&grid(&["11000", "11000", "00100", "00011"])), 3);
        let g = vec![vec![0, 0, 0], vec![1, 1, 0], vec![0, 0, 0]];
        assert_eq!(shortest_path(&g, (0, 0), (2, 0)), Some(6));
        assert_eq!(oranges_rotting(&[vec![2, 1, 1], vec![1, 1, 0], vec![0, 1, 1]]), Some(4));
        assert_eq!(oranges_rotting(&[vec![2, 1, 1], vec![0, 1, 1], vec![1, 0, 1]]), None);
    }
}
