use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct TopK<T: Ord> {
    limit: usize,
    heap: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> TopK<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            heap: BinaryHeap::new(),
        }
    }

    pub fn push(&mut self, value: T) {
        if self.limit == 0 {
            return;
        }
        if self.heap.len() < self.limit {
            self.heap.push(Reverse(value));
            return;
        }
        let should_replace = self
            .heap
            .peek()
            .map(|smallest| value > smallest.0)
            .unwrap_or(true);
        if should_replace {
            let _ = self.heap.pop();
            self.heap.push(Reverse(value));
        }
    }

    pub fn into_sorted_vec(self) -> Vec<T> {
        let mut values = self
            .heap
            .into_iter()
            .map(|entry| entry.0)
            .collect::<Vec<_>>();
        values.sort_unstable_by(|left, right| right.cmp(left));
        values
    }
}
