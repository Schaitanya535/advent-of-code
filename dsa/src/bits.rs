//! 12. Bits: u32 / u64 for masks

/// x ^ x = 0, so XOR of everything leaves the one unpaired value.
pub fn single_number(a: &[i64]) -> i64 {
    let mut x = 0;
    for v in a.iter().copied() {
        x ^= v;
    }
    x
}

/// n & (n - 1) clears the lowest set bit. (Built-in: n.count_ones())
pub fn popcount(mut n: u32) -> u32 {
    let mut count = 0;
    while n != 0 {
        n &= n - 1;
        count += 1;
    }
    count
}

/// Bitmask subsets: mask over 0..1 << n, bit i set = include a[i].
pub fn subset_sums(a: &[i64]) -> Vec<i64> {
    let n = a.len();
    let mut out = Vec::new();
    for mask in 0..1u32 << n {
        let mut sum = 0;
        for i in 0..n {
            if mask & (1 << i) != 0 {
                sum += a[i];
            }
        }
        out.push(sum);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits() {
        assert_eq!(single_number(&[4, 1, 2, 1, 2]), 4);
        assert_eq!(popcount(0b1011), 3);
        assert_eq!(subset_sums(&[1, 2]), vec![0, 1, 2, 3]);
    }
}
