pub fn my_atoi(s: String) -> i32 {
    let s = s.trim_start();
    let (sign, digits) = match s.strip_prefix('-') {
        Some(rest) => (-1i64, rest),
        None => (1i64, s.strip_prefix('+').unwrap_or(s)),
    };
    let mut n: i64 = 0;
    for d in digits.chars().map_while(|ch| ch.to_digit(10)) {
        n = n * 10 + d as i64;
        if n > i32::MAX as i64 + 1 {
            break; // already past the i32 range: clamp decides the answer
        }
    }
    (sign * n).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_vec(line: String) -> Vec<i32> {
        line.split(",")
            .map(|num| num.trim().parse::<i32>().unwrap())
            .collect()
    }

    #[test]
    fn testing_my_atoi() {
        assert_eq!(my_atoi("42".to_string()), 42);
        assert_eq!(my_atoi(" -042".to_string()), -42);
        assert_eq!(my_atoi("1337c0d3".to_string()), 1337);
        assert_eq!(my_atoi("0-1".to_string()), 0);
        assert_eq!(my_atoi("words and 897".to_string()), 0);
        assert_eq!(my_atoi("+42".to_string()), 42);
        assert_eq!(my_atoi("-91283472332".to_string()), i32::MIN);
        assert_eq!(my_atoi("91283472332".to_string()), i32::MAX);
    }
}
