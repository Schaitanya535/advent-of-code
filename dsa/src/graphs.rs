//! 9. Graphs: adjacency lists, BFS, DFS, topological sort, Dijkstra, union-find

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Adjacency list from an edge list: vec![vec![]; n], nodes are 0..n.
pub fn adjacency(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut g = vec![vec![]; n];
    for (a, b) in edges.iter().copied() {
        g[a].push(b);
        g[b].push(a); // drop this line for a directed graph
    }
    g
}

/// Unweighted shortest path: BFS. dist None = unvisited.
pub fn bfs_dist(g: &[Vec<usize>], src: usize) -> Vec<Option<usize>> {
    let mut dist = vec![None; g.len()];
    dist[src] = Some(0);
    let mut q = VecDeque::from([src]);
    while let Some(u) = q.pop_front() {
        let d = dist[u].unwrap();
        for v in g[u].iter().copied() {
            if dist[v].is_none() {
                dist[v] = Some(d + 1);
                q.push_back(v);
            }
        }
    }
    dist
}

/// Recursive DFS: an inner fn with the graph and `seen` passed explicitly.
pub fn count_components(n: usize, edges: &[(usize, usize)]) -> usize {
    fn dfs(u: usize, g: &[Vec<usize>], seen: &mut [bool]) {
        seen[u] = true;
        for v in g[u].iter().copied() {
            if !seen[v] {
                dfs(v, g, seen);
            }
        }
    }
    let g = adjacency(n, edges);
    let mut seen = vec![false; n];
    let mut count = 0;
    for u in 0..n {
        if !seen[u] {
            dfs(u, &g, &mut seen);
            count += 1;
        }
    }
    count
}

/// Kahn's topological sort. Edge (a, b) = "a before b". None if there is a cycle.
pub fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut g = vec![vec![]; n];
    let mut indeg = vec![0; n];
    for (a, b) in edges.iter().copied() {
        g[a].push(b);
        indeg[b] += 1;
    }
    let mut q: VecDeque<usize> = (0..n).filter(|&u| indeg[u] == 0).collect();
    let mut order = Vec::new();
    while let Some(u) = q.pop_front() {
        order.push(u);
        for v in g[u].iter().copied() {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    if order.len() == n { Some(order) } else { None }
}

/// Dijkstra: min-heap of (dist, node); skip stale entries instead of decrease-key.
pub fn dijkstra(n: usize, edges: &[(usize, usize, i64)], src: usize) -> Vec<i64> {
    let mut g = vec![vec![]; n];
    for (a, b, w) in edges.iter().copied() {
        g[a].push((b, w));
    }
    let mut dist = vec![i64::MAX; n];
    dist[src] = 0;
    let mut h = BinaryHeap::from([Reverse((0, src))]);
    while let Some(Reverse((d, u))) = h.pop() {
        if d > dist[u] {
            continue; // stale: a shorter path to u was already processed
        }
        for (v, w) in g[u].iter().copied() {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                h.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

/// Union-find with path compression (halving) and union by size.
pub struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Dsu {
    pub fn new(n: usize) -> Self {
        Dsu { parent: (0..n).collect(), size: vec![1; n] }
    }

    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    /// Returns false if already connected — that edge would close a cycle.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphs() {
        let g = adjacency(4, &[(0, 1), (1, 2)]);
        assert_eq!(bfs_dist(&g, 0), vec![Some(0), Some(1), Some(2), None]);
        assert_eq!(count_components(5, &[(0, 1), (1, 2), (3, 4)]), 2);
        assert_eq!(topo_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]), Some(vec![0, 1, 2, 3]));
        assert_eq!(topo_sort(2, &[(0, 1), (1, 0)]), None);
        assert_eq!(dijkstra(3, &[(0, 1, 4), (0, 2, 1), (2, 1, 2)], 0), vec![0, 3, 1]);
        let mut d = Dsu::new(4);
        assert!(d.union(0, 1));
        assert!(d.union(2, 3));
        assert!(!d.union(1, 0));
        assert_ne!(d.find(0), d.find(2));
    }
}
