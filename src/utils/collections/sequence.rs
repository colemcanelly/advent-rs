use std::hash::Hash;


pub trait Sequence
where
    for<'a> &'a Self: IntoIterator<Item = &'a <Self as Sequence>::Element>,
    Self: CustomWildcardSequence<Self::Element>,
{
    type Element: Eq + Hash;

    fn is_periodic(&self, period: usize) -> bool {
        self.check_periodicity_with_condition(period, |_| false)
    }


    fn minimum_period(&self) -> usize {
        self.get_min_period_excluding_wildcards(|_| false)
    }
}

impl<C, T> Sequence for C
    where
        for<'a> &'a C: IntoIterator<Item = &'a T>,
        C: ?Sized + CustomWildcardSequence<T>,
        T: Eq + Hash
    {
        type Element = T;
    }


pub trait WildcardPattern {
    fn is_wildcard(&self) -> bool;
}

impl<T> WildcardPattern for Option<T> {
    fn is_wildcard(&self) -> bool {
        self.is_none()
    }
}


pub trait WildcardSequence
where
    for<'a> &'a Self: IntoIterator<Item = &'a <Self as WildcardSequence>::Element>,
    Self: CustomWildcardSequence<Self::Element>,
{
    type Element: Eq + Hash + WildcardPattern;

    fn is_periodic_with_wildcard(&self, period: usize) -> bool {
        self.check_periodicity_with_condition(period, |item| item.is_wildcard())
    }


    fn minimum_period_with_wildcard(&self) -> usize {
        self.get_min_period_excluding_wildcards(|item| item.is_wildcard())
    }
}

impl<C, T> WildcardSequence for C
    where
        for<'a> &'a C: IntoIterator<Item = &'a T>,
        C: ?Sized + CustomWildcardSequence<T>,
        T: Eq + Hash + WildcardPattern
    {
        type Element = T;
    }

use implementation::CustomWildcardSequence;
mod implementation {
    use std::hash::Hash;
    use itertools::Itertools;

    pub trait CustomWildcardSequence<T>
    where
        for<'a> &'a Self: IntoIterator<Item = &'a T>,
        T: Eq + Hash,
    {
        fn check_periodicity_with_condition<F>(&self, period: usize, is_wildcard: F) -> bool
        where
            F: Fn(&T) -> bool
        {
            (0..period)
                .map(|index| self
                    .into_iter()
                    .skip(index)
                    .step_by(period)
                    .filter(|&item| !is_wildcard(item))
                )
                .all(|mut batch| {
                    let Some(first) = batch.next() else {
                        return true;
                    };
    
                    batch.all(|item| item == first)
                })
        }
    
    
        fn get_min_period_excluding_wildcards<F>(&self, is_wildcard: F) -> usize
        where
            F: Fn(&T) -> bool
        {
            let unique_items = self
                .into_iter()
                .filter(|&item| !is_wildcard(item))
                .unique()
                .count();
    
            if unique_items <= 1 {
                return 1;
            }
    
            (unique_items..=self.into_iter().count())
                .find(|&period| self.check_periodicity_with_condition(period, &is_wildcard))
                .expect("The full sequence always forms a valid pattern")
        }
    }
    
    
    impl<C: ?Sized, T> CustomWildcardSequence<T> for C
    where
        for<'a> &'a C: IntoIterator<Item = &'a T>,
        T: Eq + Hash
    {}
}




#[cfg(test)]
mod tests {
    use super::{Sequence, WildcardSequence};

    #[test]
    fn repeating_sequence() {
        let sequence = [1, 2, 3, 1, 2, 3];

        assert!(sequence.is_periodic(3));
        assert!(!sequence.is_periodic(2));
        assert_eq!(sequence.minimum_period(), 3);
    }

    #[test]
    fn partial_repetition() {
        let sequence = [1, 2, 1, 2, 1];

        assert!(sequence.is_periodic(2));
        assert_eq!(sequence.minimum_period(), 2);
        assert_eq!([1, 2, 3].minimum_period(), 3);
    }

    #[test]
    fn wildcards_match_without_hiding_conflicts() {
        let sequence = [Some(1), None, Some(1), Some(2), None, Some(2)];

        assert!(sequence.is_periodic_with_wildcard(2));
        assert!(!sequence.is_periodic_with_wildcard(1));
        assert!(!sequence.is_periodic(2));
        assert_eq!(sequence.minimum_period_with_wildcard(), 2);
    }

    #[test]
    fn empty_and_constant_sequences_have_period_one() {
        for sequence in [&[][..], &[7][..], &[7, 7, 7][..]] {
            assert!(sequence.is_periodic(1));
            assert_eq!(sequence.minimum_period(), 1);
        }

        for sequence in [
            &[][..],
            &[None, None][..],
            &[None, Some(7), None, Some(7)][..],
        ] {
            assert!(sequence.is_periodic_with_wildcard(1));
            assert_eq!(sequence.minimum_period_with_wildcard(), 1);
        }
    }
}