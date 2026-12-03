//! Specialized collection algorithms and utilities

mod frequency;
mod heap;

pub use frequency::{FrequencyMap, IntoFrequencyMap, GetsKCommon};
pub use heap::{Heap, HeapMode};