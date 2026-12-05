use num_traits::{Num, NumAssign};

pub trait Coord: Num + NumAssign + Copy + Ord {}
impl<T> Coord for T where T: Num + NumAssign + Copy + Ord {}

