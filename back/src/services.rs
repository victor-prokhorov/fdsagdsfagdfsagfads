pub const MAX_HAYSTACK_SIZE: usize = 5;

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

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(20)]
    fn needle_is_inside_the_haystack() {
        let haystack: [i32; MAX_HAYSTACK_SIZE] = kani::any();
        kani::assume(haystack.windows(2).all(|w| w[0] <= w[1]));
        let needle: i32 = kani::any();
        kani::assume(haystack.contains(&needle));

        let index = binary_search(&haystack, needle);

        assert!(index.is_some());
        assert!(haystack[index.unwrap()] == needle);
    }

    #[kani::proof]
    #[kani::unwind(20)]
    fn needle_is_not_inside_the_haystack() {
        let haystack: [i32; MAX_HAYSTACK_SIZE] = kani::any();
        kani::assume(haystack.windows(2).all(|w| w[0] <= w[1]));
        let needle: i32 = kani::any();
        kani::assume(!haystack.contains(&needle));

        let index = binary_search(&haystack, needle);

        assert!(index.is_none());
        for i in haystack {
            assert!(i != needle);
        }
    }
}
