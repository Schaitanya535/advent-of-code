//! 6. Heaps: max, min, tuples, top-k, two heaps, custom order

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// BinaryHeap is a MAX-heap. Min-heap: wrap in Reverse.
/// Tuples compare left to right, so the first field is the priority.
pub fn heap_basics() -> (Vec<i64>, Vec<i64>, Vec<(i64, char)>) {
    let mut max = BinaryHeap::new();
    let mut min = BinaryHeap::new();
    for x in [3, 1, 4, 1, 5] {
        max.push(x);
        min.push(Reverse(x));
    }
    let mut maxs = Vec::new();
    while let Some(x) = max.pop() {
        maxs.push(x);
    }
    let mut mins = Vec::new();
    while let Some(Reverse(x)) = min.pop() {
        mins.push(x); // unpack Reverse in the pattern
    }

    // (priority, payload): min by priority, ties by payload
    let mut tasks = BinaryHeap::new();
    tasks.push(Reverse((2, 'b')));
    tasks.push(Reverse((1, 'z')));
    tasks.push(Reverse((2, 'a')));
    let mut order = Vec::new();
    while let Some(Reverse(t)) = tasks.pop() {
        order.push(t);
    }
    (maxs, mins, order)
}

/// Top-k with a bounded heap: keep a MIN-heap of size k; its top is the k-th largest.
pub fn kth_largest(a: &[i64], k: usize) -> i64 {
    let mut h = BinaryHeap::new();
    for x in a.iter().copied() {
        h.push(Reverse(x));
        if h.len() > k {
            h.pop(); // drop the smallest
        }
    }
    let Reverse(top) = h.peek().copied().unwrap();
    top
}

/// k closest points: bounded MAX-heap on squared distance (integers stay Ord).
pub fn k_closest(points: &[(i64, i64)], k: usize) -> Vec<(i64, i64)> {
    let mut h = BinaryHeap::new();
    for (x, y) in points.iter().copied() {
        h.push((x * x + y * y, x, y));
        if h.len() > k {
            h.pop(); // drop the farthest
        }
    }
    // into_sorted_vec is ascending
    h.into_sorted_vec().iter().map(|&(_, x, y)| (x, y)).collect()
}

/// Merge k sorted lists: heap of (value, list index, position).
pub fn merge_k_sorted(lists: &[Vec<i64>]) -> Vec<i64> {
    let mut h = BinaryHeap::new();
    for (i, l) in lists.iter().enumerate() {
        if !l.is_empty() {
            h.push(Reverse((l[0], i, 0)));
        }
    }
    let mut out = Vec::new();
    while let Some(Reverse((v, i, j))) = h.pop() {
        out.push(v);
        if j + 1 < lists[i].len() {
            h.push(Reverse((lists[i][j + 1], i, j + 1)));
        }
    }
    out
}

/// Two heaps: running median. low = max-heap (smaller half), high = min-heap (larger half).
/// Always push through low into high, then move one back if high got bigger.
/// The moves keep both invariants; no comparisons with the median needed.
#[derive(Default)]
pub struct MedianFinder {
    low: BinaryHeap<i64>,
    high: BinaryHeap<Reverse<i64>>,
}

impl MedianFinder {
    pub fn add(&mut self, x: i64) {
        self.low.push(x);
        let top = self.low.pop().unwrap();
        self.high.push(Reverse(top));
        if self.high.len() > self.low.len() {
            let Reverse(top) = self.high.pop().unwrap();
            self.low.push(top);
        }
    }

    pub fn median(&self) -> f64 {
        let lo = self.low.peek().copied().unwrap() as f64;
        if self.low.len() > self.high.len() {
            return lo;
        }
        let Reverse(hi) = self.high.peek().copied().unwrap();
        (lo + hi as f64) / 2.0
    }
}

/// Custom order: implement Ord (and PartialOrd delegating to it).
/// Only when a tuple + Reverse can't express the order.
#[derive(PartialEq, Eq, Debug)]
pub struct Job {
    pub priority: i64,
    pub name: String,
}

impl Ord for Job {
    fn cmp(&self, other: &Self) -> Ordering {
        // higher priority first; on ties, alphabetical name first (reversed for a max-heap)
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.name.cmp(&self.name))
    }
}

impl PartialOrd for Job {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heaps() {
        let (maxs, mins, order) = heap_basics();
        assert_eq!(maxs, vec![5, 4, 3, 1, 1]);
        assert_eq!(mins, vec![1, 1, 3, 4, 5]);
        assert_eq!(order, vec![(1, 'z'), (2, 'a'), (2, 'b')]);
        assert_eq!(kth_largest(&[3, 2, 1, 5, 6, 4], 2), 5);
        assert_eq!(k_closest(&[(3, 3), (5, -1), (-2, 4)], 2), vec![(3, 3), (-2, 4)]);
        assert_eq!(merge_k_sorted(&[vec![1, 4, 5], vec![1, 3, 4], vec![2, 6]]), vec![1, 1, 2, 3, 4, 4, 5, 6]);
        let mut m = MedianFinder::default();
        m.add(1);
        m.add(2);
        assert_eq!(m.median(), 1.5);
        m.add(3);
        assert_eq!(m.median(), 2.0);
        let mut h = BinaryHeap::new();
        h.push(Job { priority: 1, name: "low".to_string() });
        h.push(Job { priority: 5, name: "b".to_string() });
        h.push(Job { priority: 5, name: "a".to_string() });
        assert_eq!(h.pop().unwrap().name, "a");
        assert_eq!(h.pop().unwrap().name, "b");
    }
}
