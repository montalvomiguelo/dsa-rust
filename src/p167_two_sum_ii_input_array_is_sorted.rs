use std::cmp::Ordering;

pub fn two_sum(numbers: Vec<i32>, target: i32) -> bool {
    let mut left = 0;
    let mut right = numbers.len() - 1;

    while left < right {
        // Handle number overflow
        let sum = match numbers[left].checked_add(numbers[right]) {
            Some(s) => s,
            None => return false,
        };

        // The "Match" pattern is cleaner than if / else if / else
        match sum.cmp(&target) {
            Ordering::Equal => return true,
            Ordering::Greater => right -= 1,
            Ordering::Less => left += 1,
        };
    }

    false
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_two_sum() {
        let numbers = vec![1, 2, 4, 6, 8, 9, 14, 15];
        let target = 13;
        assert_eq!(two_sum(numbers, target), true);
    }
}
