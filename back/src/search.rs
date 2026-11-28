// The two plain implementations, shared by the server (src/services.rs) and
// the Aeneas input (src/bin/binary_search_standalone.rs) via `include!`, so
// Kani, PropTest and the Lean proofs all check this exact code.

/// CORRECT binary search implementation
/// Uses overflow-safe midpoint calculation and correct loop condition
pub fn binary_search(haystack: &[i32], needle: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = haystack.len();
    while left < right {
        // ✓ CORRECT: left < right
        let mid = left + (right - left) / 2; // ✓ CORRECT: overflow-safe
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

/// BUGGY binary search implementation with 3 intentional bugs:
/// Bug 1: Uses `left <= right` instead of `left < right`
/// Bug 2: Uses overflow-prone midpoint calculation `(left + right) / 2`
/// Bug 3: Extra bounds check (avoids an out-of-bounds panic, but not the hang)
#[allow(dead_code)]
pub fn binary_search_buggy(haystack: &[i32], needle: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = haystack.len();
    while left <= right {
        // ✗ BUG 1: Should be left < right
        let mid = (left + right) / 2; // ✗ BUG 2: Can overflow for large indices
        if mid >= haystack.len() {
            // ✗ BUG 3: hides the out-of-bounds panic from bug 1
            return None;
        }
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
