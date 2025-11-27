pub fn is_palindrome(s: String) -> bool {
    let mut chars = s.chars();
    // .next() pulls from front, .next_back() pulls from end
    while let (Some(c1), Some(c2)) = (chars.next(), chars.next_back()) {
        if c1 != c2 {
            return false;
        }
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
