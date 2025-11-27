use std::collections::HashMap;

pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups = HashMap::new();

    for s in strs {
        let mut chars = s.chars().collect::<Vec<char>>();
        chars.sort();
        let key = chars.iter().collect::<String>();
        groups.entry(key).or_insert(Vec::new()).push(s);
    }

    groups.values().map(|v| v.clone()).collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_group_anagrams() {
        let strs = vec![
            String::from("eat"),
            String::from("tea"),
            String::from("tan"),
            String::from("ate"),
            String::from("nat"),
            String::from("bat"),
        ];

        let mut result = group_anagrams(strs);
        let mut expected = vec![
            vec![
                String::from("eat"),
                String::from("tea"),
                String::from("ate"),
            ],
            vec![String::from("tan"), String::from("nat")],
            vec![String::from("bat")],
        ];

        // Sort each inner group
        for group in &mut result {
            group.sort();
        }
        for group in &mut expected {
            group.sort();
        }

        // Sort the outer vectors
        result.sort();
        expected.sort();

        assert_eq!(result, expected);
    }
}
