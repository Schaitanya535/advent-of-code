//! LeetCode string problems solved byte-style (`s.as_bytes()`), exercising the
//! ASCII family from STYLE.md: `is_ascii_*` predicates, `eq_ignore_ascii_case`,
//! `b - b'a'` frequency arrays, `u32` bitmask sets, and `Vec<u8>` → `String`.

/// LC 125 Valid Palindrome. Two pointers on bytes:
/// `is_ascii_alphanumeric` skips junk, `eq_ignore_ascii_case` compares.
pub fn is_palindrome(s: String) -> bool {
    let b = s.as_bytes();
    let (mut l, mut r) = (0, b.len());
    loop {
        while l < r && !b[l].is_ascii_alphanumeric() {
            l += 1;
        }
        while l < r && !b[r - 1].is_ascii_alphanumeric() {
            r -= 1;
        }
        if r - l < 2 {
            return true;
        }
        if !b[l].eq_ignore_ascii_case(&b[r - 1]) {
            return false;
        }
        l += 1;
        r -= 1;
    }
}

/// LC 242 Valid Anagram. `b - b'a'` maps a lowercase letter to 0..26,
/// so a `[i32; 26]` array replaces a HashMap: +1 for s, -1 for t, all zero ⇔ anagram.
pub fn is_anagram(s: String, t: String) -> bool {
    let mut count = [0i32; 26];
    for &b in s.as_bytes() {
        count[(b - b'a') as usize] += 1;
    }
    for &b in t.as_bytes() {
        count[(b - b'a') as usize] -= 1;
    }
    count.iter().all(|&c| c == 0)
}

/// LC 3 Longest Substring Without Repeating Characters. Sliding window;
/// `[i32; 128]` of last-seen positions covers every ASCII byte, -1 = never seen.
pub fn length_of_longest_substring(s: String) -> i32 {
    let mut last = [-1i32; 128];
    let (mut start, mut best) = (0i32, 0i32);
    for (i, &b) in s.as_bytes().iter().enumerate() {
        let i = i as i32;
        start = start.max(last[b as usize] + 1);
        last[b as usize] = i;
        best = best.max(i - start + 1);
    }
    best
}

/// LC 415 Add Strings. Schoolbook addition right-to-left:
/// `b - b'0'` reads a digit, `b'0' + d` writes one, `Vec<u8>` becomes the answer
/// via `String::from_utf8` (which reuses the buffer, no copy).
pub fn add_strings(num1: String, num2: String) -> String {
    let (a, b) = (num1.as_bytes(), num2.as_bytes());
    let (mut i, mut j, mut carry) = (a.len(), b.len(), 0u8);
    let mut out = Vec::new();
    while i > 0 || j > 0 || carry > 0 {
        let mut d = carry;
        if i > 0 {
            i -= 1;
            d += a[i] - b'0';
        }
        if j > 0 {
            j -= 1;
            d += b[j] - b'0';
        }
        out.push(b'0' + d % 10);
        carry = d / 10;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

/// LC 1684 Count Consistent Strings. A set of lowercase letters fits in a `u32`:
/// bit `b - b'a'` per letter. `w ⊆ allowed` ⇔ `w_mask | allowed == allowed`.
pub fn count_consistent_strings(allowed: String, words: Vec<String>) -> i32 {
    let mask = |s: &str| s.bytes().fold(0u32, |m, b| m | 1 << (b - b'a'));
    let allowed = mask(&allowed);
    words.iter().filter(|w| (mask(w) | allowed) == allowed).count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testing_is_palindrome() {
        assert!(is_palindrome("A man, a plan, a canal: Panama".to_owned()));
        assert!(!is_palindrome("race a car".to_owned()));
        assert!(is_palindrome(" ".to_owned()));
        assert!(is_palindrome("0P".to_owned()) == false); // case-insensitive ≠ anything-goes
    }

    #[test]
    fn testing_is_anagram() {
        assert!(is_anagram("anagram".to_owned(), "nagaram".to_owned()));
        assert!(!is_anagram("rat".to_owned(), "car".to_owned()));
        assert!(!is_anagram("ab".to_owned(), "a".to_owned()));
    }

    #[test]
    fn testing_length_of_longest_substring() {
        assert_eq!(length_of_longest_substring("abcabcbb".to_owned()), 3);
        assert_eq!(length_of_longest_substring("bbbbb".to_owned()), 1);
        assert_eq!(length_of_longest_substring("pwwkew".to_owned()), 3);
        assert_eq!(length_of_longest_substring("".to_owned()), 0);
    }

    #[test]
    fn testing_add_strings() {
        assert_eq!(add_strings("11".to_owned(), "123".to_owned()), "134");
        assert_eq!(add_strings("456".to_owned(), "77".to_owned()), "533");
        assert_eq!(add_strings("0".to_owned(), "0".to_owned()), "0");
        assert_eq!(add_strings("99".to_owned(), "1".to_owned()), "100"); // carry past both
    }

    #[test]
    fn testing_count_consistent_strings() {
        let words = ["ad", "bd", "aaab", "baa", "badab"]
            .map(str::to_owned)
            .to_vec();
        assert_eq!(count_consistent_strings("ab".to_owned(), words), 2);
    }
}
