pub const MAX_HAYSTACK_SIZE: usize = 5;

// Plain implementations (shared with the Aeneas input).
#[cfg(not(verus_only))]
include!("search.rs");

// Verus-annotated copy of `binary_search`. Verus can't use search.rs because
// it needs the annotations; run_all_verifications.sh checks that the code
// (annotations stripped) is identical to search.rs.
#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {

pub open spec fn is_sorted(haystack: Seq<i32>) -> bool {
    forall|i: int, j: int| 0 <= i < j < haystack.len() ==> #[trigger] haystack[i] <= #[trigger] haystack[j]
}

pub fn binary_search(haystack: &[i32], needle: i32) -> (result: Option<usize>)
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
    while left < right
        invariant
            left <= right,
            right <= haystack@.len(),
            is_sorted(haystack@),
            forall|i: int| (0 <= i < left || right <= i < haystack@.len()) ==> haystack@[i] != needle,
            decreases right - left,
    {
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

}

#[cfg(kani)]
mod verification {
    use super::*;

    /// Any sorted haystack of length 0..=MAX_HAYSTACK_SIZE.
    fn any_sorted_haystack(buf: &[i32; MAX_HAYSTACK_SIZE]) -> &[i32] {
        let len: usize = kani::any();
        kani::assume(len <= MAX_HAYSTACK_SIZE);
        let haystack = &buf[..len];
        kani::assume(haystack.windows(2).all(|w| w[0] <= w[1]));
        haystack
    }

    #[kani::proof]
    #[kani::unwind(7)]
    fn needle_is_inside_the_haystack() {
        let buf: [i32; MAX_HAYSTACK_SIZE] = kani::any();
        let haystack = any_sorted_haystack(&buf);
        let needle: i32 = kani::any();
        kani::assume(haystack.contains(&needle));

        let index = binary_search(haystack, needle);

        assert!(index.is_some());
        assert!(haystack[index.unwrap()] == needle);
    }

    #[kani::proof]
    #[kani::unwind(7)]
    fn needle_is_not_inside_the_haystack() {
        let buf: [i32; MAX_HAYSTACK_SIZE] = kani::any();
        let haystack = any_sorted_haystack(&buf);
        let needle: i32 = kani::any();
        kani::assume(!haystack.contains(&needle));

        assert!(binary_search(haystack, needle).is_none());
    }

    /// EXPECTED TO FAIL: the buggy version can loop forever, which Kani
    /// reports as a failed unwinding assertion.
    #[kani::proof]
    #[kani::unwind(7)]
    fn buggy_terminates() {
        let buf: [i32; MAX_HAYSTACK_SIZE] = kani::any();
        let haystack = any_sorted_haystack(&buf);
        let needle: i32 = kani::any();
        let _ = binary_search_buggy(haystack, needle);
    }
}
