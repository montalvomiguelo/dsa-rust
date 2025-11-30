pub fn find_length(nums: &[i32], k: i32) -> i32 {
    let mut left = 0;
    let mut ans = 0;
    // Handle potential overflow
    let mut curr: i64 = 0;

    for (right, &num) in nums.iter().enumerate() {
        curr += num as i64;

        while curr > k as i64 {
            curr -= nums[left] as i64;
            left += 1;
        }

        ans = ans.max(right - left + 1);
    }

    ans as i32
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_find_length() {
        assert_eq!(find_length(&vec![3, 1, 2, 7, 4, 2, 1, 1, 5], 8), 4)
    }
}
