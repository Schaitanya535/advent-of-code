//! 2. Strings: building, indexing, parsing, windows

use std::collections::{HashMap, VecDeque};

/// Char by char: push / push_str. One formatted piece: format!.
pub fn build_demo(name: &str, nums: &[i64]) -> String {
    let mut s = String::new();
    s.push_str("hi ");
    s.push_str(name);
    s.push(':');
    for n in nums.iter().copied() {
        s.push_str(&format!(" {n}"));
    }
    s
}

/// A list of pieces: collect, then join once.
pub fn join_demo(nums: &[i64]) -> String {
    let parts: Vec<String> = nums.iter().map(|n| n.to_string()).collect();
    parts.join(",")
}

/// Run-length encoding "aaabcc" -> "a3bc2". Positions -> Vec<char>.
pub fn compress(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let mut j = i;
        while j < c.len() && c[j] == c[i] {
            j += 1;
        }
        out.push(c[i]);
        if j - i > 1 {
            out.push_str(&(j - i).to_string());
        }
        i = j;
    }
    out
}

/// Two pointers from both ends. Clean with a chain, then compare by position.
pub fn is_palindrome(s: &str) -> bool {
    let c: Vec<char> = s
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    if c.is_empty() {
        return true;
    }
    let (mut i, mut j) = (0, c.len() - 1);
    while i < j {
        if c[i] != c[j] {
            return false;
        }
        i += 1;
        j -= 1;
    }
    true
}

/// Letter arithmetic on bytes.
pub fn caesar(s: &str, k: u8) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_lowercase() {
            out.push(((b - b'a' + k % 26) % 26 + b'a') as char);
        } else {
            out.push(b as char);
        }
    }
    out
}

/// Split, reverse, join.
pub fn reverse_words(s: &str) -> String {
    let words: Vec<&str> = s.split_whitespace().rev().collect();
    words.join(" ")
}

/// Parsing "x=10, y=-3": split + trim + split_once + parse::<i64>().
pub fn parse_pairs(s: &str) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let (key, val) = part.trim().split_once('=').unwrap();
        out.push((key.to_owned(), val.parse::<i64>().unwrap()));
    }
    out
}

/// Variable sliding window: longest substring without repeating chars.
/// last[ch] = last index of ch; jump the left edge past it.
pub fn longest_unique_substring(s: &str) -> usize {
    let mut last: HashMap<char, usize> = HashMap::new();
    let (mut left, mut best) = (0, 0);
    for (right, ch) in s.chars().enumerate() {
        if let Some(prev) = last.get(&ch).copied() {
            if prev >= left {
                left = prev + 1;
            }
        }
        last.insert(ch, right);
        best = best.max(right - left + 1);
    }
    best
}

/// Expand around each center (odd and even). Pointers that step below 0 -> i64.
pub fn longest_palindrome(s: &str) -> String {
    let c = s.as_bytes();
    // let c: Vec<char> = s.chars().collect();
    let n = c.len() as i64;
    let (mut start, mut len) = (0, 0);
    for center in 0..n {
        for (mut l, mut r) in [(center, center), (center, center + 1)] {
            while l >= 0 && r < n && c[l as usize] == c[r as usize] {
                l -= 1;
                r += 1;
            }
            let found = (r - l - 1) as usize;
            if found > len {
                len = found;
                start = (l + 1) as usize;
            }
        }
    }

    String::from_utf8(c[start..start + len].to_vec()).unwrap()
}

/// Fixed-alphabet counts with an array instead of a HashMap.
pub fn is_anagram(a: &str, b: &str) -> bool {
    let mut cnt = [0i64; 26];
    for x in a.bytes() {
        cnt[(x - b'a') as usize] += 1;
    }
    for x in b.bytes() {
        cnt[(x - b'a') as usize] -= 1;
    }
    cnt == [0; 26]
}

pub fn score_of_string(s: String) -> i32 {
    let s = s.as_bytes();

    s.windows(2)
        .map(|x| (x[1] as i32 - x[0] as i32).abs())
        .sum()
}

pub fn longest_common_prefix(strs: Vec<String>) -> String {
    let mut s = String::new();
    let strs: Vec<_> = strs.iter().map(|s| s.as_bytes()).collect();
    let first_str = strs.first().unwrap();
    for i in 0..first_str.len() {
        let ch = first_str[i];
        if strs.iter().all(|x| x.len() > i && x[i] == ch) {
            s.push(ch as char);
        } else {
            break;
        }
    }
    s
}

pub fn longest_common_prefix_idiomatic(strs: Vec<String>) -> String {
    let Some(first) = strs.first() else {
        return String::new();
    };

    let len = first
        .bytes()
        .enumerate()
        .take_while(|&(i, ch)| strs.iter().all(|str| str.as_bytes().get(i) == Some(&ch)))
        .count();
    first[..len].to_string()
}

pub fn is_valid_parenthesis(s: String) -> bool {
    let open_parenthesis = vec!['{', '[', '('];
    let closed_parenthesis = vec!['}', ']', ')'];
    let mut stack: VecDeque<char> = VecDeque::new();

    for ch in s.chars() {
        if open_parenthesis.contains(&ch) {
            stack.push_back(ch);
        } else {
            let Some(idx) = closed_parenthesis.iter().position(|&x| x == ch) else {
                return false;
            };
            let Some(_) = stack.pop_back_if(|x| open_parenthesis[idx] == *x) else {
                return false;
            };
        };
    }
    stack.is_empty()
}

pub fn is_valid_parenthesis_idiomatic(s: String) -> bool {
    let mut stack: Vec<char> = vec![];

    for ch in s.chars() {
        match ch {
            '[' => stack.push(']'),
            '(' => stack.push(')'),
            '{' => stack.push('}'),
            _ => {
                if stack.pop() != Some(ch) {
                    return false;
                }
            }
        }
    }
    stack.is_empty()
}

pub fn min_deletion(s: String, k: i32) -> i32 {
    let mut map: HashMap<char, i32> = HashMap::new();
    for ch in s.chars() {
        *map.entry(ch).or_default() += 1;
    }

    let mut vector: Vec<i32> = map.into_values().collect();

    vector.sort();

    vector
        .iter()
        .take((vector.len()).saturating_sub(k as usize))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings() {
        assert_eq!(build_demo("bo", &[1, 2]), "hi bo: 1 2");
        assert_eq!(join_demo(&[1, 2, 3]), "1,2,3");
        assert_eq!(compress("aaabcc"), "a3bc2");
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(!is_palindrome("race a car"));
        assert_eq!(caesar("xyz!", 3), "abc!");
        assert_eq!(reverse_words("  the sky  is blue "), "blue is sky the");
        assert_eq!(
            parse_pairs("x=10, y=-3"),
            vec![("x".to_owned(), 10), ("y".to_owned(), -3)]
        );
        assert_eq!(longest_unique_substring("abcabcbb"), 3);
        assert_eq!(longest_unique_substring("abba"), 2);
        assert_eq!(longest_palindrome("babad"), "bab");
        assert_eq!(longest_palindrome("cbbd"), "bb");
        assert!(is_anagram("anagram", "nagaram"));
    }

    #[test]
    fn score_string() {
        assert_eq!(score_of_string("hello".to_string()), 13);
        assert_eq!(score_of_string("zaz".to_string()), 50);
    }

    #[test]
    fn longest_common_prefix_test() {
        let strs: Vec<String> = vec!["dog".to_string(), "racecar".to_string(), "car".to_string()];
        let strs2: Vec<String> = vec![
            "flower".to_string(),
            "flow".to_string(),
            "flight".to_string(),
        ];
        assert_eq!(longest_common_prefix_idiomatic(strs), "");
        assert_eq!(longest_common_prefix_idiomatic(strs2), "fl");
    }

    #[test]
    fn is_valid_paren() {
        assert_eq!(is_valid_parenthesis("()".to_string()), true);
        assert_eq!(is_valid_parenthesis("()[]{}".to_string()), true);
        assert_eq!(is_valid_parenthesis("(]".to_string()), false);
        assert_eq!(is_valid_parenthesis("([])".to_string()), true);
        assert_eq!(is_valid_parenthesis("([)]".to_string()), false);

        assert_eq!(is_valid_parenthesis_idiomatic("()".to_string()), true);
        assert_eq!(is_valid_parenthesis_idiomatic("()[]{}".to_string()), true);
        assert_eq!(is_valid_parenthesis_idiomatic("(]".to_string()), false);
        assert_eq!(is_valid_parenthesis_idiomatic("([])".to_string()), true);
        assert_eq!(is_valid_parenthesis_idiomatic("([)]".to_string()), false);
    }

    #[test]
    fn min_dels() {
        assert_eq!(min_deletion("abc".to_string(), 2), 1);
        assert_eq!(min_deletion("aabb".to_string(), 2), 0);
        assert_eq!(min_deletion("yyyzz".to_string(), 1), 2);
        // k > distinct chars: len - k would underflow; saturating_sub makes it 0
        assert_eq!(min_deletion("abc".to_string(), 5), 0);
        assert_eq!(min_deletion("aab".to_string(), 0), 3);
    }
}
