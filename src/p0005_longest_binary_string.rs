pub fn longest_binary_string(s: &str) -> i32 {
    let mut left = 0;
    let mut ans = 0;
    let mut curr = 0;
    let chars = s.as_bytes();

    for (right, &c) in chars.iter().enumerate() {
        if c == b'0' {
            curr += 1;
        }

        while curr > 1 {
            if chars[left] == b'0' {
                curr -= 1;
            }
            left += 1;
        }

        ans = ans.max(right - left + 1);
    }

    ans as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest_binary_string() {
        let s = String::from("1101100111");
        assert_eq!(longest_binary_string(&s), 5);
    }
}
