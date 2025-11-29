pub fn is_subsequence(s: String, t: String) -> bool {
    // Make a peekable iterator
    let mut s_chars = s.bytes().peekable();

    for c in t.bytes() {
        // Peeek the current character
        if let Some(&curr) = s_chars.peek() {
            if c == curr {
                s_chars.next();
            }
        }
    }

    // Is iterator empty?
    s_chars.peek().is_none()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_is_subsequence() {
        assert!(is_subsequence(String::from("abc"), String::from("ahbgdc")));
    }
}
