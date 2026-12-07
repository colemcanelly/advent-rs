//! Specialized collection algorithms and utilities

mod frequency;
mod heap;
mod sequence;

pub use frequency::{FrequencyMap, IntoFrequencyMap, GetsKCommon};
pub use heap::{Heap, HeapMode};
pub use sequence::{Sequence, WildcardSequence, WildcardPattern};