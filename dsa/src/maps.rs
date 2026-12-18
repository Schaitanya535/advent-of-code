//! 1. Hash maps and sets

use std::collections::{BTreeMap, HashMap, HashSet};

/// Count occurrences.
pub fn counts(xs: &[i64]) -> HashMap<i64, usize> {
    let mut m = HashMap::new();
    for x in xs.iter().copied() {
        m.entry(x).and_modify(|n| *n += 1).or_insert(1);
    }
    m
}

/// Group by a computed key. The key is a letter-count array: arrays are Hash + Eq,
/// so they work as map keys.
pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<[usize; 26], Vec<String>> = HashMap::new();
    for &w in words.iter() {
        let mut key = [0; 26];
        for b in w.bytes() {
            key[(b - b'a') as usize] += 1;
        }
        groups.entry(key).or_default().push(w.to_owned());
    }
    let mut out: Vec<Vec<String>> = groups.into_values().collect();
    for g in out.iter_mut() {
        g.sort();
    }
    out.sort(); // HashMap order is random; sort for a stable answer
    out
}

/// "Have I seen the complement?" — one pass, value -> index.
pub fn two_sum(nums: &[i64], target: i64) -> Option<(usize, usize)> {
    let mut seen: HashMap<i64, usize> = HashMap::new();
    for (i, x) in nums.iter().copied().enumerate() {
        if let Some(j) = seen.get(&(target - x)).copied() {
            return Some((j, i));
        }
        seen.insert(x, i);
    }
    None
}

/// Count, then sort the (key, count) pairs. Ties broken by key for a stable answer.
pub fn top_k_frequent(nums: &[i64], k: usize) -> Vec<i64> {
    let mut pairs: Vec<(i64, usize)> = counts(nums).into_iter().collect();
    pairs.sort_by_key(|&(x, n)| (std::cmp::Reverse(n), x));
    pairs.iter().take(k).map(|&(x, _)| x).collect()
}

/// Set membership: start counting only at the beginning of a run (x - 1 absent). O(n).
pub fn longest_consecutive(nums: &[i64]) -> usize {
    let set: HashSet<i64> = nums.iter().copied().collect();
    let mut best = 0;
    for x in set.iter().copied() {
        if set.contains(&(x - 1)) {
            continue;
        }
        let mut len = 1;
        while set.contains(&(x + len as i64)) {
            len += 1;
        }
        best = best.max(len);
    }
    best
}

/// BTreeMap: same API as HashMap but iterates in key order.
pub fn sorted_char_counts(s: &str) -> Vec<(char, usize)> {
    let mut m = BTreeMap::new();
    for c in s.chars() {
        m.entry(c).and_modify(|n| *n += 1).or_insert(1);
    }
    m.into_iter().collect()
}

/// BTreeMap range query: the largest key <= x.
pub fn floor_key(m: &BTreeMap<i64, &str>, x: i64) -> Option<i64> {
    let (k, _) = m.range(..=x).next_back()?;
    Some(*k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps() {
        assert_eq!(counts(&[1, 2, 1])[&1], 2);
        assert_eq!(
            group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"]),
            vec![vec!["ate", "eat", "tea"], vec!["bat"], vec!["nat", "tan"]]
        );
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(top_k_frequent(&[1, 1, 1, 2, 2, 3], 2), vec![1, 2]);
        assert_eq!(longest_consecutive(&[100, 4, 200, 1, 3, 2]), 4);
        assert_eq!(sorted_char_counts("banana"), vec![('a', 3), ('b', 1), ('n', 2)]);
        let m = BTreeMap::from([(1, "a"), (5, "b"), (9, "c")]);
        assert_eq!(floor_key(&m, 7), Some(5));
        assert_eq!(floor_key(&m, 0), None);
    }
}
