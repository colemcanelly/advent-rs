//! Frequency map utilities

use std::collections::HashMap;
use std::hash::Hash;
use crate::collections::HeapMode;

pub type FrequencyMap<T> = HashMap<T, usize>;

pub trait IntoFrequencyMap<T>
where
    Self: Sized + IntoIterator<Item = T>,
    T: Eq + Hash
{
    /// Build a frequency map from an iterable of items.
    ///
    /// # Example
    /// ```
    /// use advent::collections::IntoFrequencyMap;
    /// 
    /// let nums = vec![1, 2, 2, 3, 3, 3];
    /// let freq = nums.into_frequency_map();
    /// assert_eq!(freq[&3], 3);
    /// ```
    /// 
    /// # Time Complexity
    ///
    /// *O*(*n*), where *n* is the number of items in the iterator.
    fn into_frequency_map(self) -> FrequencyMap<T> {
        self
            .into_iter()
            .fold(HashMap::new(), |mut acc, n| {
                *acc.entry(n).or_insert(0) += 1;
                acc
            })
    }
}

impl<I, T> IntoFrequencyMap<T> for I
where
    I: IntoIterator<Item = T>,
    T: Eq + Hash {}

mod sealed {
    use std::hash::Hash;
    use crate::collections::{Heap, HeapMode};

    pub trait GetsKCommonBase<T>
    where
        Self: Sized + IntoIterator<Item = (T, Self::Count)>,
        T: Eq + Ord,
    {
        type Count: Ord;
        fn k_common(self, k: usize, mode: HeapMode) -> Vec<T> {
            self
                .into_iter()
                .fold(Heap::with_capacity(mode, k + 1), |mut acc, (num, freq)| {
                    acc.push((freq, num));
                    (acc.len() > k).then(|| acc.pop());
                    acc
                })
                .into_iter()
                .map(|(_, num)| num)
                .collect()
        }
    }

    impl<T> GetsKCommonBase<T> for super::FrequencyMap<T>
    where
        T: Eq + Hash + Ord
    {
        type Count = usize;
    }


    impl<'a, T> GetsKCommonBase<&'a T> for &'a super::FrequencyMap<T>
    where
        T: Eq + Hash + Ord
    {
        type Count =  &'a usize;
    }
}
use sealed::GetsKCommonBase;

pub trait GetsKCommon<T: Eq + Ord>: GetsKCommonBase<T> {
    /// Borrow the top K most common items (requires binding to variable)
    /// # Time Complexity
    ///
    /// *O*(*n* log(*k*)), where *n* is the number of items in the iterator and *k* is the number of top items to retrieve.
    fn k_most_common(self, k: usize) -> Vec<T> {
        self.k_common(k, HeapMode::Min)
    }


    /// Borrow the top K least common items (requires binding to variable)
    /// 
    /// # Time Complexity
    ///
    /// *O*(*n* log(*k*)), where *n* is the number of items in the iterator and *k* is the number of bottom items to retrieve.
    fn k_least_common(self, k: usize) -> Vec<T> {
        self.k_common(k, HeapMode::Max)
    }
    
    fn most_common(self) -> Option<T> {
        self.k_most_common(1).into_iter().next()
    }
    
    fn least_common(self) -> Option<T> {
        self.k_least_common(1).into_iter().next()
    }
}

impl<T, M> GetsKCommon<T> for M
where
    T: Eq + Hash + Ord,
    M: GetsKCommonBase<T> {}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_top_k_by_frequency() {
        let nums = vec![1, 2, 2, 3, 3, 3];
        // One-off fluent call: works now!
        let result = nums.into_frequency_map().k_most_common(2);
        assert_eq!(result.len(), 2);
        assert!(result.contains(&&3));
        assert!(result.contains(&&2));
    }

    #[test]
    fn test_bottom_k_by_frequency() {
        let nums = vec![1, 2, 2, 3, 3, 3];
        let result = nums.into_frequency_map().k_least_common(2);
        assert_eq!(result.len(), 2);
        assert!(result.contains(&&1));
        assert!(result.contains(&&2));
    }    

    #[test]
    fn test_reusable_binding() {
        let nums = vec![1, 2, 2, 3, 3, 3];
        // Reusable: bind once, query multiple times
        let freq_map = &nums.into_frequency_map();
        let top_2 = freq_map.k_most_common(2);
        let bottom_2 = freq_map.k_least_common(2);
        
        assert_eq!(top_2.len(), 2);
        assert!(top_2.contains(&&3));
        assert!(top_2.contains(&&2));
        assert_eq!(bottom_2.len(), 2);
        assert!(bottom_2.contains(&&1));
        assert!(bottom_2.contains(&&2));
    }
}