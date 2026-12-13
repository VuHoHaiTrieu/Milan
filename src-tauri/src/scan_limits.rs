//! Small, dependency-free resource primitives shared by traversal and fixture tests.
pub const MAX_ACTIVE: usize = 2;
pub const MAX_HISTORY: usize = 8;
pub const MAX_SCOPES: usize = 16;
#[cfg(windows)]
pub const MAX_PENDING: usize = 256;
#[cfg(windows)]
pub const MAX_ENTRIES: u64 = 100_000;
pub const MAX_PATH: usize = 2048;
pub const MAX_ERRORS: usize = 100;
pub const MAX_TOP_N: usize = 100;
#[cfg(any(windows, test))]
pub const MAX_DUPLICATE_BUCKETS: usize = 4096;
#[cfg(any(windows, test))]
pub const MAX_DUPLICATE_ENTRIES: usize = 512;
#[cfg(any(windows, test))]
pub const MAX_DUPLICATE_GROUPS: usize = 100;

#[cfg(any(windows, test))]
pub fn retain_largest<T: Ord>(items: &mut Vec<T>, value: T, limit: usize) {
    let limit = limit.clamp(1, MAX_TOP_N);
    let index = items.partition_point(|item| item > &value);
    if index < limit {
        items.insert(index, value);
        items.truncate(limit);
    }
}

#[cfg(any(windows, test))]
pub fn push_bounded<T>(items: &mut Vec<T>, value: T, limit: usize) -> bool {
    if items.len() >= limit {
        return false;
    }
    items.push(value);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_fixture_never_retains_all_entries() {
        let mut values = Vec::new();
        for value in 0..100_000 {
            retain_largest(&mut values, value, 20);
            assert!(values.len() <= 20);
        }
        assert_eq!(values, (99_980..100_000).rev().collect::<Vec<_>>());
    }
    #[test]
    fn quota_rejects_without_silent_eviction() {
        let mut queue = vec![1, 2];
        assert!(!push_bounded(&mut queue, 3, 2));
        assert_eq!(queue, vec![1, 2]);
    }
    #[test]
    fn unknown_size_ranks_below_known_zero_and_limits_are_clamped() {
        let mut values = Vec::new();
        retain_largest(&mut values, (None, "unknown"), 1);
        retain_largest(&mut values, (Some(0u64), "empty"), 1);
        assert_eq!(values, vec![(Some(0), "empty")]);
        let mut minimum = Vec::new();
        let mut maximum = Vec::new();
        for value in 0..1000 {
            retain_largest(&mut minimum, value, 0);
            retain_largest(&mut maximum, value, usize::MAX);
            assert!(minimum.len() <= 1);
            assert!(maximum.len() <= MAX_TOP_N);
        }
        assert_eq!(minimum, vec![999]);
        assert_eq!(maximum, (900..1000).rev().collect::<Vec<_>>());
    }
}
