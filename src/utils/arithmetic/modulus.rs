use num_traits::{One, Euclid, PrimInt, Signed};


pub trait OneBasedMod {
    /// Returns the result of a one-based modulus operation.
    /// 
    /// Changes the range of the modulus ring from [0, modulus) to [1, modulus].
    fn one_based_mod(&self, modulus: Self) -> Self;
}


impl<N> OneBasedMod for N
where
    N: PrimInt + Signed + Euclid + One
{
    fn one_based_mod(&self, modulus: Self) -> Self {
        (*self - N::one()).rem_euclid(&modulus) + N::one()
    }
}