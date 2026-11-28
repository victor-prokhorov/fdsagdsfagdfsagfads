// EXPECTED TO FAIL: the buggy binary search (code identical to
// src/search.rs) with the same spec as the correct one in src/services.rs.
// The invariant is one the buggy code really maintains (left may reach
// right + 1), so Verus rejects it only for its real defects: the loop
// doesn't always make progress (`decreases`), and `left + right` may overflow.
use vstd::prelude::*;

verus! {

pub open spec fn is_sorted(haystack: Seq<i32>) -> bool {
    forall|i: int, j: int| 0 <= i < j < haystack.len() ==> #[trigger] haystack[i] <= #[trigger] haystack[j]
}

pub fn binary_search_buggy(haystack: &[i32], needle: i32) -> (result: Option<usize>)
    requires
        is_sorted(haystack@),
    ensures
        match result {
            Some(i) => i < haystack@.len() && haystack@[i as int] == needle,
            None => forall|i: int| 0 <= i < haystack@.len() ==> haystack@[i] != needle,
        }
{
    let mut left = 0;
    let mut right = haystack.len();
    while left <= right
        invariant
            left <= right + 1,
            right <= haystack@.len(),
            is_sorted(haystack@),
            forall|i: int| (0 <= i < left || right <= i < haystack@.len()) ==> haystack@[i] != needle,
            decreases right + 1 - left,
    {
        let mid = (left + right) / 2;
        if mid >= haystack.len() {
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

}
