pub fn two_sum(numbers: Vec<i32>, target: i32) -> bool {
    let mut left = 0;
    let mut right = numbers.len() - 1;

    while left < right {
        let sum = numbers[left] + numbers[right];
        if sum == target {
            return true;
        }

        if sum > target {
            right -= 1;
        } else {
            left += 1;
        }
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
