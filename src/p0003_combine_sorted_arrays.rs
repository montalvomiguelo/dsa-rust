pub fn combine(arr1: &[i32], arr2: &[i32]) -> Vec<i32> {
    let mut i = 0;
    let mut j = 0;
    // Optimize allocation
    let mut ans: Vec<i32> = Vec::with_capacity(arr1.len() + arr2.len());

    while i < arr1.len() && j < arr2.len() {
        let ni = arr1[i];
        let nj = arr2[j];

        if ni < nj {
            ans.push(ni);
            i += 1;
        } else {
            ans.push(nj);
            j += 1;
        }
    }

    // Slice optimization (bulk copy)
    if i < arr1.len() {
        ans.extend_from_slice(&arr1[i..])
    }

    if j < arr2.len() {
        ans.extend_from_slice(&arr2[j..])
    }

    ans
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_combine() {
        let arr1: [i32; 4] = [1, 4, 7, 20];
        let arr2: [i32; 3] = [3, 5, 6];
        assert_eq!(combine(&arr1, &arr2).len(), 7);
    }
}
