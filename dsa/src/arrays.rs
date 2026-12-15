//! 3. Arrays: prefix sums, two pointers, windows, binary search, sorting, matrices

use std::cmp::Reverse;
use std::collections::HashMap;

/// Prefix sums: pre has n + 1 entries, sum(a[l..r]) = pre[r] - pre[l].
pub fn prefix_sums(a: &[i64]) -> Vec<i64> {
    let mut pre = vec![0; a.len() + 1];
    for i in 0..a.len() {
        pre[i + 1] = pre[i] + a[i];
    }
    pre
}

/// Prefix sum + hashmap: number of subarrays summing to k.
/// A subarray ending here sums to k iff some earlier prefix == current - k.
pub fn subarray_sum_k(a: &[i64], k: i64) -> usize {
    let mut seen: HashMap<i64, usize> = HashMap::from([(0, 1)]); // the empty prefix
    let (mut sum, mut count) = (0, 0);
    for x in a.iter().copied() {
        sum += x;
        count += seen.get(&(sum - k)).copied().unwrap_or(0);
        seen.entry(sum).and_modify(|n| *n += 1).or_insert(1);
    }
    count
}

/// Two pointers on a sorted array.
pub fn two_sum_sorted(a: &[i64], target: i64) -> Option<(usize, usize)> {
    if a.is_empty() {
        return None;
    }
    let (mut i, mut j) = (0, a.len() - 1);
    while i < j {
        let s = a[i] + a[j];
        if s == target {
            return Some((i, j));
        } else if s < target {
            i += 1;
        } else {
            j -= 1;
        }
    }
    None
}

/// Read/write pointers, in place, changing the length -> &mut Vec.
pub fn dedup_sorted(a: &mut Vec<i64>) -> usize {
    if a.is_empty() {
        return 0;
    }
    let mut w = 1;
    for r in 1..a.len() {
        if a[r] != a[w - 1] {
            a[w] = a[r];
            w += 1;
        }
    }
    a.truncate(w);
    w
}

/// Variable window: shortest subarray with sum >= target (all positive).
pub fn min_window_len(a: &[i64], target: i64) -> usize {
    let (mut left, mut sum, mut best) = (0, 0, usize::MAX);
    for right in 0..a.len() {
        sum += a[right];
        while sum >= target {
            best = best.min(right - left + 1);
            sum -= a[left];
            left += 1;
        }
    }
    if best == usize::MAX { 0 } else { best }
}

/// Lower bound by hand: first index with a[i] >= t. Half-open [lo, hi).
/// Same as a.partition_point(|&x| x < t).
pub fn lower_bound(a: &[i64], t: i64) -> usize {
    let (mut lo, mut hi) = (0, a.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if a[mid] < t {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Binary search on the answer: smallest speed that eats all piles within h hours.
/// The test "speed works" is false...false,true...true — find the first true.
pub fn min_eating_speed(piles: &[i64], h: i64) -> i64 {
    let (mut lo, mut hi) = (1, piles.iter().copied().max().unwrap());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let hours: i64 = piles.iter().copied().map(|p| (p + mid - 1) / mid).sum();
        if hours <= h {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// Kadane: best subarray ending here = max(x, best ending before + x).
pub fn max_subarray(a: &[i64]) -> i64 {
    let (mut cur, mut best) = (a[0], a[0]);
    for x in a[1..].iter().copied() {
        cur = x.max(cur + x);
        best = best.max(cur);
    }
    best
}

/// Sort intervals by start, extend the last one or start a new one.
pub fn merge_intervals(v: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut v = v.to_vec();
    v.sort(); // tuples sort by first, then second
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (s, e) in v.iter().copied() {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

/// Sorting recipes.
pub fn sorting_demo() -> (Vec<i64>, Vec<(String, i64)>, Vec<f64>) {
    let mut a = vec![3, 1, 2];
    a.sort_by_key(|&x| Reverse(x)); // descending

    // by score descending, then name ascending
    let mut people = vec![("bo".to_string(), 90), ("al".to_string(), 90), ("cy".to_string(), 95)];
    people.sort_by_key(|(name, score)| (Reverse(*score), name.clone()));

    // floats: total_cmp, because f64 is not Ord
    let mut f: Vec<f64> = vec![2.5, -1.0, 0.5];
    f.sort_by(|x, y| x.total_cmp(y));
    (a, people, f)
}

/// Left and right passes: product of everything except self, no division.
pub fn product_except_self(a: &[i64]) -> Vec<i64> {
    let n = a.len();
    let mut out = vec![1; n];
    let mut left = 1;
    for i in 0..n {
        out[i] = left;
        left *= a[i];
    }
    let mut right = 1;
    for i in (0..n).rev() {
        out[i] *= right;
        right *= a[i];
    }
    out
}

/// Dutch national flag: three pointers and swap. In place -> &mut [T].
pub fn sort_colors(a: &mut [i64]) {
    let (mut lo, mut i, mut hi) = (0, 0, a.len());
    while i < hi {
        match a[i] {
            0 => {
                a.swap(lo, i);
                lo += 1;
                i += 1;
            }
            2 => {
                hi -= 1;
                a.swap(i, hi); // don't advance i: the swapped-in value is unchecked
            }
            _ => i += 1,
        }
    }
}

/// Rotate 90° clockwise = transpose + reverse each row.
pub fn rotate(m: &mut [Vec<i64>]) {
    let n = m.len();
    for i in 0..n {
        for j in i + 1..n {
            let tmp = m[i][j]; // copy out: m[i][j] and m[j][i] can't both be borrowed mutably
            m[i][j] = m[j][i];
            m[j][i] = tmp;
        }
    }
    for row in m.iter_mut() {
        row.reverse();
    }
}

/// Spiral order with four shrinking bounds. Bounds step below 0 -> i64.
pub fn spiral(m: &[Vec<i64>]) -> Vec<i64> {
    let mut out = Vec::new();
    if m.is_empty() {
        return out;
    }
    let (mut top, mut bottom) = (0, m.len() as i64 - 1);
    let (mut left, mut right) = (0, m[0].len() as i64 - 1);
    while top <= bottom && left <= right {
        for c in left..=right {
            out.push(m[top as usize][c as usize]);
        }
        top += 1;
        for r in top..=bottom {
            out.push(m[r as usize][right as usize]);
        }
        right -= 1;
        if top <= bottom {
            for c in (left..=right).rev() {
                out.push(m[bottom as usize][c as usize]);
            }
            bottom -= 1;
        }
        if left <= right {
            for r in (top..=bottom).rev() {
                out.push(m[r as usize][left as usize]);
            }
            left += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrays() {
        let pre = prefix_sums(&[1, 2, 3, 4]);
        assert_eq!(pre[3] - pre[1], 5); // sum of a[1..3]
        assert_eq!(subarray_sum_k(&[1, 1, 1], 2), 2);
        assert_eq!(two_sum_sorted(&[1, 3, 4, 6], 7), Some((0, 3)));
        let mut v = vec![1, 1, 2, 3, 3];
        assert_eq!(dedup_sorted(&mut v), 3);
        assert_eq!(v, vec![1, 2, 3]);
        assert_eq!(min_window_len(&[2, 3, 1, 2, 4, 3], 7), 2);
        assert_eq!(lower_bound(&[1, 3, 3, 5], 3), 1);
        assert_eq!([1, 3, 3, 5].partition_point(|&x| x < 3), 1);
        assert_eq!(min_eating_speed(&[3, 6, 7, 11], 8), 4);
        assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(merge_intervals(&[(8, 10), (1, 3), (2, 6)]), vec![(1, 6), (8, 10)]);
        let (a, people, f) = sorting_demo();
        assert_eq!(a, vec![3, 2, 1]);
        assert_eq!(people[0].0, "cy");
        assert_eq!(people[1].0, "al");
        assert_eq!(f, vec![-1.0, 0.5, 2.5]);
        assert_eq!(product_except_self(&[1, 2, 3, 4]), vec![24, 12, 8, 6]);
        let mut c = vec![2, 0, 2, 1, 1, 0];
        sort_colors(&mut c);
        assert_eq!(c, vec![0, 0, 1, 1, 2, 2]);
        let mut m = vec![vec![1, 2], vec![3, 4]];
        rotate(&mut m);
        assert_eq!(m, vec![vec![3, 1], vec![4, 2]]);
        assert_eq!(spiral(&[vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]), vec![1, 2, 3, 6, 9, 8, 7, 4, 5]);
    }
}
