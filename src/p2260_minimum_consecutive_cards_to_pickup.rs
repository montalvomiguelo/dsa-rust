use std::collections::HashMap;

pub fn minimum_card_pickup(cards: &[i32]) -> Option<i32> {
    let mut map = HashMap::new();
    let mut ans = usize::MAX;
    for (i, &card) in cards.iter().enumerate() {
        if let Some(j) = map.insert(card, i) {
            ans = ans.min(i - j + 1);
        }
    }
    if ans == usize::MAX {
        None
    } else {
        Some(ans as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minimum_card_pickup() {
        let cards = vec![1, 2, 6, 2, 2];
        assert_eq!(minimum_card_pickup(&cards), Some(2));
    }
}
