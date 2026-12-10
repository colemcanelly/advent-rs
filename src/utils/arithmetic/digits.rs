use num_traits::{Euclid, PrimInt, Zero};

pub trait IntegerDigits: Sized
where
    Self: Euclid + PrimInt + Zero + From<u8>,
{
    /// Replaces every occurrence of decimal digit `from` with `to`.
    ///
    /// Panics if the resulting integer overflows.
    fn replace_digit(&self, from: Self, to: Self) -> Self;

    /// Appends `d` on the right (`self * 10 + d`), returning `None` on overflow.
    fn append_digit(&self, d: Self) -> Option<Self>;

    /// Returns the number of decimal digits, counting zero as one digit.
    fn get_order(&self) -> u32;

    /// Iterates over decimal digits from least to most significant; reverse for the opposite order.
    fn digits(&self) -> Digits<Self>;
}

impl<N> IntegerDigits for N
where
    N: Euclid + PrimInt + Zero + From<u8>,
{
    fn replace_digit(&self, from: Self, to: Self) -> Self {
        self.digits()
            .rev()
            .map(|d| (d == from).then_some(to).unwrap_or(d))
            .fold(0.into(), |acc: Self, d| {
                acc.append_digit(d).expect("Integer overflow")
            })
    }

    fn append_digit(&self, d: Self) -> Option<Self> {
        self.checked_mul(&10.into())?.checked_add(&d)
    }

    fn get_order(&self) -> u32 {
        let mut order = 1;
        let mut n = *self / 10.into();
        while n != N::zero() {
            n = n / 10.into();
            order += 1;
        }
        order
    }

    fn digits(&self) -> Digits<Self> {
        Digits {
            n: *self,
            order: self.get_order(),
        }
    }
}

pub struct Digits<N>
where
    N: Euclid + PrimInt + Zero + From<u8>,
{
    n: N,
    order: u32,
}

impl<N> Iterator for Digits<N>
where
    N: Euclid + PrimInt + Zero + From<u8>,
{
    type Item = N;

    fn next(&mut self) -> Option<Self::Item> {
        let Self { n, order } = self;
        if *n == N::zero() && order == &0 {
            return None;
        }
        let (div, digit) = n.div_rem_euclid(&10.into());
        self.n = div;
        self.order -= 1;
        Some(digit)
    }
}

impl<N> DoubleEndedIterator for Digits<N>
where
    N: Euclid + PrimInt + Zero + From<u8>,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        let Self { n, order } = self;
        if n == &N::zero() && order == &0 {
            return None;
        }
        let pow_ten = 10.pow(*order - 1);
        let (digit, rem) = n.to_i128()?.div_rem_euclid(&pow_ten);

        let cast = |x: i128|
            <N as num_traits::NumCast>::from(x).expect("must fit in N");

        self.n = cast(rem);
        self.order -= 1;
        Some(cast(digit))
    }
}

#[cfg(test)]
mod tests {
    use crate::arithmetic::digits::IntegerDigits;

    #[test]
    fn digits_iterator() {
        let mut it = 12345.digits();

        assert_eq!(it.next(), Some(5));
        assert_eq!(it.next(), Some(4));
        assert_eq!(it.next(), Some(3));
        assert_eq!(it.next(), Some(2));
        assert_eq!(it.next(), Some(1));
        assert_eq!(it.next(), None);
    }

    #[test]
    fn replace_digit() {
        assert_eq!(808.replace_digit(8, 1), 101);
        assert_eq!(9999.replace_digit(9, 0), 0);
        assert_eq!(12345.replace_digit(1, 9), 92345);
        assert_eq!(100.replace_digit(1, 4), 400);
        assert_eq!(0.replace_digit(0, 4), 4);
    }

    #[test]
    fn get_order() {
        assert_eq!(12345.get_order(), 5);
        assert_eq!(0.get_order(), 1);
        assert_eq!(9.get_order(), 1);
    }
}
