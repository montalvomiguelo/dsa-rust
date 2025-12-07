pub fn is_subsequence(s: &str, t: &str) -> bool {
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
        let s = String::from("abc");
        let t = String::from("ahbgdc");
        assert!(is_subsequence(&s, &t));
    }
}
