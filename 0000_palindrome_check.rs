fn main() {
    println!("{}", is_palindrome(String::from("racecar")));
}

fn is_palindrome(s: String) -> bool {
    let mut left = 0;
    let chars = s.as_bytes();
    let mut right = s.len() - 1;
    while left < right {
        if chars[left] != chars[right] {
            return false;
        }
        left += 1;
        right -= 1;
    }
    true
}
