pub fn find_length(nums: &[i32], k: i32) -> i32 {
    let mut left = 0;
    let mut ans = 0;
    let mut curr = 0;
    let n = nums.len();

    for right in 0..n {
        curr += nums[right];

        while curr > k {
            curr -= nums[left];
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
