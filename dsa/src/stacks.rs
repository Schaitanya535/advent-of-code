//! 4. Stacks and queues: matching, monotonic stack, monotonic deque

use std::collections::VecDeque;

/// Stack = Vec (push / pop / last).
pub fn valid_parens(s: &str) -> bool {
    let mut st: Vec<char> = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => st.push(c),
            ')' | ']' | '}' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if st.pop() != Some(want) {
                    return false;
                }
            }
            _ => {}
        }
    }
    st.is_empty()
}

/// Monotonic stack of indices: "next greater element" family.
/// The stack holds days still waiting for a warmer one; a warmer day resolves them.
pub fn daily_temperatures(t: &[i64]) -> Vec<usize> {
    let mut ans = vec![0; t.len()];
    let mut st: Vec<usize> = Vec::new();
    for i in 0..t.len() {
        while let Some(j) = st.last().copied() {
            if t[j] >= t[i] {
                break;
            }
            st.pop();
            ans[j] = i - j;
        }
        st.push(i);
    }
    ans
}

/// Monotonic stack, harder: largest rectangle in a histogram.
/// A sentinel 0 at the end flushes the stack, so no cleanup loop is needed.
pub fn largest_rectangle(h: &[i64]) -> i64 {
    let mut st: Vec<usize> = Vec::new();
    let mut best = 0;
    for i in 0..=h.len() {
        let cur = if i == h.len() { 0 } else { h[i] };
        while let Some(top) = st.last().copied() {
            if h[top] <= cur {
                break;
            }
            st.pop();
            let left = match st.last().copied() {
                Some(l) => l + 1,
                None => 0,
            };
            best = best.max(h[top] * (i - left) as i64);
        }
        st.push(i);
    }
    best
}

/// Monotonic deque: sliding window maximum. Front = index of the current max.
pub fn window_max(a: &[i64], k: usize) -> Vec<i64> {
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::new();
    for i in 0..a.len() {
        if let Some(f) = dq.front().copied() {
            if f + k <= i {
                dq.pop_front(); // fell out of the window
            }
        }
        while let Some(b) = dq.back().copied() {
            if a[b] > a[i] {
                break;
            }
            dq.pop_back(); // can never be a max again
        }
        dq.push_back(i);
        if i + 1 >= k {
            out.push(a[dq[0]]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stacks() {
        assert!(valid_parens("({[]})"));
        assert!(!valid_parens("(]"));
        assert!(!valid_parens("(("));
        assert_eq!(daily_temperatures(&[73, 74, 75, 71, 69, 72, 76, 73]), vec![1, 1, 4, 2, 1, 1, 0, 0]);
        assert_eq!(largest_rectangle(&[2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(window_max(&[1, 3, -1, -3, 5, 3, 6, 7], 3), vec![3, 3, 5, 5, 6, 7]);
    }
}
