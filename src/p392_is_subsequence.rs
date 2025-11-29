pub fn is_subsequence(s: String, t: String) -> bool {
    let mut i = 0;
    let mut j = 0;

    let s_chars = s.as_bytes();
    let t_chars = t.as_bytes();

    while i < s.len() && j < t.len() {
        if s_chars[i] == t_chars[j] {
            i += 1;
        }
        j += 1;
    }

    i == s.len()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_is_subsequence() {
        assert!(is_subsequence(String::from("abc"), String::from("ahbgdc")));
    }
}
