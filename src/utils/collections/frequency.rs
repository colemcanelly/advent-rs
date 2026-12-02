//! Frequency map utilities

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

pub type FrequencyMap<T> = HashMap<T, usize>;

pub trait IntoFrequencyMap<T> {
    /// Build a frequency map from an iterable of items.
    ///
    /// # Example
    /// ```ignore
    /// let nums = vec![1, 2, 2, 3, 3, 3];
    /// let freq = frequency_map(nums);
    /// assert_eq!(freq[&3], 3);
    /// ```
    fn into_frequency_map(self) -> FrequencyMap<T>;
}

impl<I, T> IntoFrequencyMap<T> for I
where
    I: IntoIterator<Item = T>,
    T: Eq + Hash,
{
    fn into_frequency_map(self) -> FrequencyMap<T> {
        self
            .into_iter()
            .fold(HashMap::new(), |mut acc, n| {
                *acc.entry(n).or_insert(0) += 1;
                acc
            })
    }
}

pub trait FrequencyMapExt<T>: Sized {
    /// Borrow the top K most common items (requires binding to variable)
    fn k_most_common(self, k: usize) -> Vec<T>;
    
    /// Borrow the top K least common items (requires binding to variable)
    fn k_least_common(self, k: usize) -> Vec<T>;
    
    fn most_common(self) -> Option<T> {
        self.k_most_common(1).into_iter().next()
    }
    
    fn least_common(self) -> Option<T> {
        self.k_least_common(1).into_iter().next()
    }
}

impl<T> FrequencyMapExt<T> for FrequencyMap<T>
where
    T: Eq + Hash + Ord + Clone,
{
    fn k_most_common(self, k: usize) -> Vec<T> {
        self
            .into_iter()
            .fold(BinaryHeap::with_capacity(k + 1), |mut acc, (num, freq)| {
                acc.push(Reverse((freq, num)));
                (acc.len() > k).then(|| acc.pop());
                acc
            })
            .into_iter()
            .map(|Reverse((_, num))| num)
            .collect()
    }

    fn k_least_common(self, k: usize) -> Vec<T> {
        self
            .into_iter()
            .fold(BinaryHeap::with_capacity(k + 1), |mut acc, (num, freq)| {
                acc.push((freq, num));
                (acc.len() > k).then(|| acc.pop());
                acc
            })
            .into_iter()
            .map(|(_, num)| num)
            .collect()
    }
}


impl<'a, T> FrequencyMapExt<&'a T> for &'a FrequencyMap<T>
where
    T: Eq + Hash + Ord + Clone,
{
    fn k_most_common(self, k: usize) -> Vec<&'a T> {
        self
            .iter()
            .fold(BinaryHeap::with_capacity(k + 1), |mut acc, (num, freq)| {
                acc.push(Reverse((freq, num)));
                (acc.len() > k).then(|| acc.pop());
                acc
            })
            .into_iter()
            .map(|Reverse((_, num))| num)
            .collect()
    }

    fn k_least_common(self, k: usize) -> Vec<&'a T> {
        self
            .iter()
            .fold(BinaryHeap::with_capacity(k + 1), |mut acc, (num, freq)| {
                acc.push((freq, num));
                (acc.len() > k).then(|| acc.pop());
                acc
            })
            .into_iter()
            .map(|(_, num)| num)
            .collect()
    }
}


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
        assert_eq!(bottom_2.len(), 2);
    }

}