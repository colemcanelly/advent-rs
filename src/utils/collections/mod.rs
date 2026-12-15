//! Specialized collection algorithms and utilities

mod frequency;
mod heap;
mod sequence;
mod split_next;

pub use frequency::{FrequencyMap, IntoFrequencyMap, GetsKCommon};
pub use heap::{Heap, HeapMode};
pub use sequence::{Sequence, WildcardSequence, WildcardPattern};
pub use split_next::SplitFirstIter;