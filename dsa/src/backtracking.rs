//! 11. Backtracking: choose, recurse, un-choose
//!
//! One shape: `path.push(x); go(..); path.pop();`. Record `path.clone()` at the leaves.

/// Subsets: record the current path, then try every later element.
pub fn subsets(a: &[i64]) -> Vec<Vec<i64>> {
    fn go(start: usize, a: &[i64], path: &mut Vec<i64>, out: &mut Vec<Vec<i64>>) {
        out.push(path.clone());
        for i in start..a.len() {
            path.push(a[i]);
            go(i + 1, a, path, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    go(0, a, &mut Vec::new(), &mut out);
    out
}

/// Permutations: a `used` array instead of a start index.
pub fn permutations(a: &[i64]) -> Vec<Vec<i64>> {
    fn go(a: &[i64], used: &mut [bool], path: &mut Vec<i64>, out: &mut Vec<Vec<i64>>) {
        if path.len() == a.len() {
            out.push(path.clone());
            return;
        }
        for i in 0..a.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            path.push(a[i]);
            go(a, used, path, out);
            path.pop();
            used[i] = false;
        }
    }
    let mut out = Vec::new();
    go(a, &mut vec![false; a.len()], &mut Vec::new(), &mut out);
    out
}

/// Combination sum (reuse allowed): recurse with the same index; skip when over.
pub fn combination_sum(cands: &[i64], target: i64) -> Vec<Vec<i64>> {
    fn go(start: usize, left: i64, c: &[i64], path: &mut Vec<i64>, out: &mut Vec<Vec<i64>>) {
        if left == 0 {
            out.push(path.clone());
            return;
        }
        for i in start..c.len() {
            if c[i] > left {
                continue;
            }
            path.push(c[i]);
            go(i, left - c[i], c, path, out); // i, not i + 1: reuse allowed
            path.pop();
        }
    }
    let mut out = Vec::new();
    go(0, target, cands, &mut Vec::new(), &mut out);
    out
}

/// Backtracking that builds strings: balanced parentheses.
pub fn generate_parens(n: usize) -> Vec<String> {
    fn go(open: usize, close: usize, n: usize, s: &mut String, out: &mut Vec<String>) {
        if s.len() == 2 * n {
            out.push(s.clone());
            return;
        }
        if open < n {
            s.push('(');
            go(open + 1, close, n, s, out);
            s.pop();
        }
        if close < open {
            s.push(')');
            go(open, close + 1, n, s, out);
            s.pop();
        }
    }
    let mut out = Vec::new();
    go(0, 0, n, &mut String::new(), &mut out);
    out
}

/// N-queens count: used columns and diagonals (r - c and r + c identify a diagonal).
pub fn n_queens(n: usize) -> usize {
    fn go(r: usize, n: usize, cols: &mut [bool], d1: &mut [bool], d2: &mut [bool]) -> usize {
        if r == n {
            return 1;
        }
        let mut count = 0;
        for c in 0..n {
            let (a, b) = (r + n - c, r + c); // r - c shifted by n so it's never negative
            if cols[c] || d1[a] || d2[b] {
                continue;
            }
            cols[c] = true;
            d1[a] = true;
            d2[b] = true;
            count += go(r + 1, n, cols, d1, d2);
            cols[c] = false;
            d1[a] = false;
            d2[b] = false;
        }
        count
    }
    go(0, n, &mut vec![false; n], &mut vec![false; 2 * n], &mut vec![false; 2 * n])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backtracking() {
        assert_eq!(subsets(&[1, 2]), vec![vec![], vec![1], vec![1, 2], vec![2]]);
        assert_eq!(permutations(&[1, 2, 3]).len(), 6);
        assert_eq!(combination_sum(&[2, 3, 6, 7], 7), vec![vec![2, 2, 3], vec![7]]);
        assert_eq!(generate_parens(3), vec!["((()))", "(()())", "(())()", "()(())", "()()()"]);
        assert_eq!(n_queens(8), 92);
    }
}
