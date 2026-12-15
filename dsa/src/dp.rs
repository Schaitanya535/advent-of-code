//! 10. Dynamic programming
//!
//! Recipe: (1) define the state in words ("dp[i] = best answer using the first i items"),
//! (2) write the transition, (3) set the base cases, (4) pick the loop order so every
//! dp[..] you read is already filled. Size tables n + 1 so dp[0] is the empty case and
//! you never index -1.

use std::collections::{HashMap, HashSet};

/// 1D with rolling variables: house robber. dp[i] = max(dp[i-1], dp[i-2] + a[i]).
pub fn rob(a: &[i64]) -> i64 {
    let (mut prev2, mut prev1) = (0, 0);
    for x in a.iter().copied() {
        let cur = prev1.max(prev2 + x);
        prev2 = prev1;
        prev1 = cur;
    }
    prev1
}

/// Unbounded (each coin reusable): loop amounts upward. Sentinel = "impossible".
/// Amounts are table indices, so usize.
pub fn coin_change(coins: &[usize], amount: usize) -> Option<usize> {
    let mut dp = vec![usize::MAX; amount + 1];
    dp[0] = 0;
    for a in 1..=amount {
        for c in coins.iter().copied() {
            if c <= a && dp[a - c] != usize::MAX {
                dp[a] = dp[a].min(dp[a - c] + 1);
            }
        }
    }
    if dp[amount] == usize::MAX { None } else { Some(dp[amount]) }
}

/// 0/1 knapsack (each item once): loop capacity DOWNWARD so an item isn't reused.
pub fn knapsack(items: &[(usize, i64)], cap: usize) -> i64 {
    let mut dp = vec![0; cap + 1]; // dp[w] = best value with weight <= w
    for (weight, value) in items.iter().copied() {
        for w in (weight..=cap).rev() {
            dp[w] = dp[w].max(dp[w - weight] + value);
        }
    }
    dp[cap]
}

/// LIS in O(n log n): tails[k] = smallest tail of an increasing run of length k + 1.
pub fn lis(a: &[i64]) -> usize {
    let mut tails: Vec<i64> = Vec::new();
    for x in a.iter().copied() {
        let i = tails.partition_point(|&t| t < x);
        if i == tails.len() {
            tails.push(x);
        } else {
            tails[i] = x;
        }
    }
    tails.len()
}

/// 2D over two strings: LCS. dp[i][j] = LCS of a[..i] and b[..j].
pub fn lcs(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[a.len()][b.len()]
}

/// Edit distance: base row/column = cost of inserting/deleting everything.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        dp[i][0] = i;
    }
    for j in 0..=b.len() {
        dp[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1]
            } else {
                1 + dp[i - 1][j - 1].min(dp[i - 1][j]).min(dp[i][j - 1])
            };
        }
    }
    dp[a.len()][b.len()]
}

/// Grid DP: paths moving right/down, avoiding obstacles (1).
pub fn unique_paths(g: &[Vec<u8>]) -> usize {
    let (rows, cols) = (g.len(), g[0].len());
    let mut dp = vec![vec![0; cols]; rows];
    for r in 0..rows {
        for c in 0..cols {
            if g[r][c] == 1 {
                continue;
            }
            if r == 0 && c == 0 {
                dp[r][c] = 1;
                continue;
            }
            let up = if r > 0 { dp[r - 1][c] } else { 0 };
            let left = if c > 0 { dp[r][c - 1] } else { 0 };
            dp[r][c] = up + left;
        }
    }
    dp[rows - 1][cols - 1]
}

/// Prefix DP over a string: word break. dp[i] = s[..i] can be segmented.
/// ASCII substrings as set keys -> &s[j..i].
pub fn word_break(s: &str, words: &[&str]) -> bool {
    let dict: HashSet<&str> = words.iter().copied().collect();
    let n = s.len();
    let mut dp = vec![false; n + 1];
    dp[0] = true;
    for i in 1..=n {
        for j in 0..i {
            if dp[j] && dict.contains(&s[j..i]) {
                dp[i] = true;
                break;
            }
        }
    }
    dp[n]
}

/// Top-down memo: an inner fn with `memo: &mut HashMap`. Decode ways "226" -> 3.
pub fn num_decodings(s: &str) -> usize {
    fn go(i: usize, c: &[char], memo: &mut HashMap<usize, usize>) -> usize {
        if i == c.len() {
            return 1;
        }
        if c[i] == '0' {
            return 0;
        }
        if let Some(v) = memo.get(&i).copied() {
            return v;
        }
        let mut ways = go(i + 1, c, memo);
        if i + 1 < c.len() && (c[i] == '1' || (c[i] == '2' && c[i + 1] <= '6')) {
            ways += go(i + 2, c, memo);
        }
        memo.insert(i, ways);
        ways
    }
    let c: Vec<char> = s.chars().collect();
    go(0, &c, &mut HashMap::new())
}

/// Interval DP: longest palindromic subsequence. dp[i][j] over c[i..=j];
/// loop i downward so dp[i + 1][..] is ready.
pub fn longest_pal_subseq(s: &str) -> usize {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    if n == 0 {
        return 0;
    }
    let mut dp = vec![vec![0; n]; n];
    for i in (0..n).rev() {
        dp[i][i] = 1;
        for j in i + 1..n {
            dp[i][j] = if c[i] == c[j] {
                dp[i + 1][j - 1] + 2
            } else {
                dp[i + 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[0][n - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dp() {
        assert_eq!(rob(&[2, 7, 9, 3, 1]), 12);
        assert_eq!(coin_change(&[1, 2, 5], 11), Some(3));
        assert_eq!(coin_change(&[2], 3), None);
        assert_eq!(knapsack(&[(1, 1), (3, 4), (4, 5), (5, 7)], 7), 9);
        assert_eq!(lis(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
        assert_eq!(lcs("abcde", "ace"), 3);
        assert_eq!(edit_distance("horse", "ros"), 3);
        assert_eq!(unique_paths(&[vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]]), 2);
        assert!(word_break("leetcode", &["leet", "code"]));
        assert!(!word_break("catsandog", &["cats", "dog", "sand", "and", "cat"]));
        assert_eq!(num_decodings("226"), 3);
        assert_eq!(num_decodings("06"), 0);
        assert_eq!(longest_pal_subseq("bbbab"), 4);
    }
}
