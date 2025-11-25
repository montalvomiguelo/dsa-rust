pub fn is_palindrome(s: String) -> bool {
    let mut left = 0;
    let chars = s.as_bytes();
    let mut right = s.len() - 1;
    while left < right {
        if chars[left] != chars[right] {
            return false;
        }
        left += 1;
        right -= 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_palindrome() {
        assert_eq!(is_palindrome(String::from("racecar")), true);
    }
}
