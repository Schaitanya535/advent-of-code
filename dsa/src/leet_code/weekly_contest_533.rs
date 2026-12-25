fn calculate_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
    let chars = chars.as_bytes();
    let word = word.as_bytes();
    let mut count = 0;
    let mut char_lim = [0i32; 26];
    for i in 0..chars.len() {
        let b = chars[i];
        char_lim[(b - b'a') as usize] = limits[i];
    }
    for b in word {
        if char_lim[(b - b'a') as usize] != 0 {
            count += 1;
            char_lim[(b - b'a') as usize] -= 1;
        }
    }
    count
}

pub fn extremum_ratio_sum(nums: Vec<i32>) -> i64 {
    let mut count = 0;
    let mut curr = nums[0];
    let len = nums.len();
    let mut i = 0;
    while i < len {
        let mut curr_count = 0;
        while i < len && nums[i] == curr {
            curr_count += 1;
            i += 1;
        }
        count += ((curr_count) * (curr_count + 1)) / 2;
        if i < len {
            curr = nums[i];
        }
    }
    count
}

/*

You are given an integer array nums of length n.
Replace every nums[i] with any integer in the range [1, nums[i]] (inclusive).
An array is good if the absolute difference between every pair of adjacent elements is at most 1. An array of length 1 is always good.
Return the number of distinct good arrays that can be obtained.
Since the answer may be very large, return it modulo 109 + 7.

*/

/// DP over (position, last value): f(i, v) = good prefixes ending with value v at i.
/// Cut test: the suffix only sees the value at i, so that's the whole state.
/// Transition: f(i, v) = f(i-1, v-1) + f(i-1, v) + f(i-1, v+1), for v in [1, cap[i]].
fn count_good_arrays(nums: Vec<i32>) -> i32 {
    const MOD: i64 = 1_000_000_007;
    let n = nums.len();

    // Values step by at most 1 per position, so a[i] <= nums[j] + |i - j| for every j.
    // Two sweeps compute that min: the tightest cap each position can actually reach.
    let mut cap: Vec<i64> = nums.iter().map(|&x| x as i64).collect();
    for i in 1..n {
        cap[i] = cap[i].min(cap[i - 1] + 1);
    }
    for i in (0..n - 1).rev() {
        cap[i] = cap[i].min(cap[i + 1] + 1);
    }

    // prev[v] = ways to end the prefix with value v. 1-indexed; slots 0 and max_v+1
    // stay 0 forever, so v-1 / v+1 never need bounds checks.
    let max_v = cap.iter().copied().max().unwrap() as usize;
    let mut prev = vec![0i64; max_v + 2];
    prev[1..=cap[0] as usize].fill(1);

    for &c in &cap[1..] {
        let mut next = vec![0i64; max_v + 2];
        for v in 1..=c as usize {
            next[v] = (prev[v - 1] + prev[v] + prev[v + 1]) % MOD;
        }
        prev = next;
    }

    (prev.iter().fold(0, |acc, x| (acc + x) % MOD)) as i32
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn total_char_score_test() {
        let word: String = "aabbc".to_string();
        let chars: String = "abc".to_string();
        let limits: Vec<i32> = vec![2, 1, 3];
        assert_eq!(calculate_score(word, chars, limits), 4);

        let word: String = "aba".to_string();
        let chars: String = "abc".to_string();
        let limits: Vec<i32> = vec![1, 2, 5];
        assert_eq!(calculate_score(word, chars, limits), 2);

        let word: String = "leetcode".to_string();
        let chars: String = "etc".to_string();
        let limits: Vec<i32> = vec![2, 1, 2];
        assert_eq!(calculate_score(word, chars, limits), 4);
    }

    #[test]
    fn extremum_ratio_sum_test() {
        assert_eq!(extremum_ratio_sum(vec![2, 2, 5]), 4);
        assert_eq!(extremum_ratio_sum(vec![4, 8]), 2);
        assert_eq!(extremum_ratio_sum(vec![1]), 1);
    }

    #[test]
    fn good_array_test() {
        assert_eq!(count_good_arrays(vec![1, 100, 3]), 5);
        assert_eq!(count_good_arrays(vec![100, 1, 2]), 4);
        assert_eq!(count_good_arrays(vec![2, 100, 2]), 9);
    }
}
