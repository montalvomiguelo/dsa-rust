pub fn check_for_target(numbers: &[i32], target: i32) -> bool {
    let mut left = 0;
    let mut right = numbers.len() - 1;
    let target = target as i64;

    while left < right {
        let sum: i64 = numbers[left] as i64 + numbers[right] as i64;
        if sum == target {
            return true;
        }

        if sum > target {
            right -= 1;
        } else {
            left += 1
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_for_target() {
        let numbers = vec![1, 2, 4, 6, 8, 9, 14, 15];
        let target = 13;
        assert_eq!(check_for_target(&numbers, target), true);
    }
}
