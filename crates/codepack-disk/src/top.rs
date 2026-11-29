use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::detect::Category;

/// A candidate for one of the report's top lists. The order is total — size first, then
/// the lexicographically smaller path ranks higher — so which entries survive the limit
/// does not depend on the order threads finished in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ranked {
    pub(crate) bytes: u64,
    pub(crate) path: String,
    pub(crate) files: u64,
    pub(crate) is_dir: bool,
    pub(crate) category: Option<Category>,
}

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        self.bytes
            .cmp(&other.bytes)
            .then_with(|| other.path.cmp(&self.path))
            .then_with(|| self.files.cmp(&other.files))
            .then_with(|| self.is_dir.cmp(&other.is_dir))
            .then_with(|| self.category.cmp(&other.category))
    }
}

impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The `limit` largest items seen so far.
#[derive(Debug)]
pub(crate) struct TopN {
    limit: usize,
    heap: BinaryHeap<Reverse<Ranked>>,
}

impl TopN {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            limit,
            heap: BinaryHeap::new(),
        }
    }

    /// Whether an item of this size could still enter, so a caller can skip building
    /// the path of one that cannot.
    pub(crate) fn accepts(&self, bytes: u64) -> bool {
        self.limit > 0
            && (self.heap.len() < self.limit
                || self
                    .heap
                    .peek()
                    .is_some_and(|Reverse(smallest)| bytes >= smallest.bytes))
    }

    pub(crate) fn push(&mut self, item: Ranked) {
        if !self.accepts(item.bytes) {
            return;
        }
        self.heap.push(Reverse(item));
        if self.heap.len() > self.limit {
            self.heap.pop();
        }
    }

    pub(crate) fn merge(&mut self, other: TopN) {
        for Reverse(item) in other.heap {
            self.push(item);
        }
    }

    /// Largest first.
    pub(crate) fn into_sorted(self) -> Vec<Ranked> {
        self.heap
            .into_sorted_vec()
            .into_iter()
            .map(|Reverse(item)| item)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(bytes: u64, path: &str) -> Ranked {
        Ranked {
            bytes,
            path: path.to_string(),
            files: 1,
            is_dir: false,
            category: None,
        }
    }

    fn paths(top: TopN) -> Vec<String> {
        top.into_sorted().into_iter().map(|r| r.path).collect()
    }

    #[test]
    fn keeps_only_the_largest_in_descending_order() {
        let mut top = TopN::new(2);
        for (bytes, path) in [(1, "a"), (9, "b"), (5, "c"), (7, "d")] {
            top.push(item(bytes, path));
        }
        assert_eq!(paths(top), ["b", "d"]);
    }

    #[test]
    fn ties_resolve_by_path_whatever_the_insertion_order() {
        for order in [["a", "b", "c"], ["c", "b", "a"], ["b", "c", "a"]] {
            let mut top = TopN::new(2);
            for path in order {
                top.push(item(3, path));
            }
            assert_eq!(paths(top), ["a", "b"], "{order:?}");
        }
    }

    #[test]
    fn a_zero_limit_keeps_nothing() {
        let mut top = TopN::new(0);
        assert!(!top.accepts(u64::MAX));
        top.push(item(1, "a"));
        assert!(paths(top).is_empty());
    }

    #[test]
    fn an_unbounded_limit_does_not_preallocate() {
        let mut top = TopN::new(usize::MAX);
        top.push(item(1, "a"));
        assert_eq!(paths(top), ["a"]);
    }

    #[test]
    fn the_heap_never_exceeds_its_limit() {
        let mut top = TopN::new(3);
        for index in 0..10_000u64 {
            top.push(item(index, "f"));
        }
        assert_eq!(top.heap.len(), 3);
    }
}
