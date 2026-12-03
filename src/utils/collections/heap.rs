use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub enum HeapMode {
    Min,
    Max,
}

pub enum Heap<T: Ord> {
    Min(BinaryHeap<Reverse<T>>),
    Max(BinaryHeap<T>),
}

impl<T: Ord> Heap<T> {
    pub fn with_capacity(mode: HeapMode, capacity: usize) -> Self {
        match mode {
            HeapMode::Min => Heap::Min(BinaryHeap::with_capacity(capacity)),
            HeapMode::Max => Heap::Max(BinaryHeap::with_capacity(capacity)),
        }
    }

    #[allow(dead_code)]
    pub fn new(mode: HeapMode) -> Self {
        Self::with_capacity(mode, 0)
    }

    pub fn len(&self) -> usize {
        match self {
            Heap::Min(h) => h.len(),
            Heap::Max(h) => h.len(),
        }
    }

    pub fn push(&mut self, item: T) {
        match self {
            Heap::Min(h) => h.push(Reverse(item)),
            Heap::Max(h) => h.push(item),
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        match self {
            Heap::Min(h) => h.pop().map(|Reverse(x)| x),
            Heap::Max(h) => h.pop(),
        }
    }
}

pub struct DynamicHeapIntoIter<T: Ord>(Heap<T>);

impl<T: Ord> Iterator for DynamicHeapIntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}

impl<T: Ord> IntoIterator for Heap<T> {
    type Item = T;
    type IntoIter = DynamicHeapIntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        DynamicHeapIntoIter(self)
    }
}