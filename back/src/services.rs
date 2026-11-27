pub fn binary_search(haystack: &[i32], needle: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = haystack.len();
    while left < right {
        let mid = left + (right - left) / 2;
        if haystack[mid] == needle {
            return Some(mid);
        } else if haystack[mid] < needle {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    None
}
