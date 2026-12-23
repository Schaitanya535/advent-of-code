//! String problems: own attempts first, `_idiomatic` reworks beside them.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    u8,
};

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

pub fn appeal_sum_minor_opt(s: String) -> i64 {
    let s_bytes = s.as_bytes();
    let mut sum = 0;
    for i in 0..s_bytes.len() {
        let mut set: HashSet<u8> = HashSet::new();
        for j in i..s_bytes.len() {
            set.insert(s_bytes[j]);
            sum += set.len() as i64;
        }
    }
    sum
}

pub fn appeal_sum_contribution(s: String) -> i64 {
    let s_bytes = s.as_bytes();
    let n = s_bytes.len() as i64;
    let mut sum = 0;
    let mut last = [-1i64; 26];

    for (p, b) in s_bytes.iter().enumerate() {
        let (p, c) = (p as i64, (b - b'a'));
        sum += (p - last[c as usize]) * (n - p);
        last[c as usize] = p;
    }
    sum
}

pub fn appeal_sum(s: String) -> i64 {
    let s_bytes = s.as_bytes();
    let mut sum = 0;
    for i in 0..s_bytes.len() {
        for j in i..s_bytes.len() {
            let sub_str = &s_bytes[i..=j];
            let mut set: HashSet<u8> = HashSet::new();
            for s in sub_str {
                set.insert(*s);
            }
            sum += set.len() as i64;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn appeal() {
        assert_eq!(appeal_sum("abbca".to_owned()), 28);
        assert_eq!(appeal_sum("code".to_owned()), 20);
        assert_eq!(appeal_sum_minor_opt("abbca".to_owned()), 28);
        assert_eq!(appeal_sum_minor_opt("code".to_owned()), 20);
        assert_eq!(appeal_sum_contribution("abbca".to_owned()), 28);
        assert_eq!(appeal_sum_contribution("code".to_owned()), 20);
    }
}
