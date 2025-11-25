fn main() {
    let numbers = vec![1, 2, 4, 6, 8, 9, 14, 15];
    let target = 13;
    println!("{}", check_for_target(numbers, target));
}

fn check_for_target(numbers: Vec<i32>, target: i32) -> bool {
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
            left += 1
        }
    }

    false
}
