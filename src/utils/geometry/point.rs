use std::fmt::Display;
use num_complex::Complex;

use crate::geometry::kdtree::KdPoint;




#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Point(pub i32, pub i32);

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self(x, y)
    }

    pub fn distance(&self, other: &Self) -> f64 {
        let dx = self.0 - other.0;
        let dy = self.1 - other.1;
        ((dx * dx + dy * dy) as f64).sqrt()
    }

    pub fn manhattan_distance(&self, other: &Self) -> i32 {
        (self.0 - other.0).abs() + (self.1 - other.1).abs()
    }

    pub fn vector_between(&self, other: &Self) -> Vector {
        Vector::new(other.0 - self.0, other.1 - self.1)
    }

    pub fn within_bounds(&self, x_lim: i32, y_lim: i32) -> bool {
        self.0 >= 0 && self.0 < x_lim && self.1 >= 0 && self.1 < y_lim
    }

    pub fn within_square(&self, size: i32) -> bool {
        self.within_bounds(size, size)
    }
}

impl From<Complex<i32>> for Point {
    fn from(value: Complex<i32>) -> Self {
        Self(value.re, value.im)
    }
}

impl From<Complex<f64>> for Point {
    fn from(value: Complex<f64>) -> Self {
        Self(value.re.round() as i32, value.im.round() as i32)
    }
}

impl Into<Complex<i32>> for Point {
    fn into(self) -> Complex<i32> {
        Complex::new(self.0, self.1)
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Point(x, y) = self;
        write!(f, "{x},{y}")
    }
}


impl KdPoint<2> for Point {
    type Scalar = i32;
    #[inline]
    fn coords(&self) -> &[i32; 2] {
        // SAFETY: #[repr(C)] guarantees [i32; 2] layout
        unsafe { &*(self as *const Point as *const [i32; 2]) }
    }
}



pub struct Vector(pub i32, pub i32);

impl Vector {
    pub fn new(x: i32, y: i32) -> Self {
        Self(x, y)
    }

    pub fn magnitude(&self) -> f64 {
        ((self.0 * self.0 + self.1 * self.1) as f64).sqrt()
    }

    pub fn rotate_90(&self) -> Self {
        Self(self.1, -self.0)
    }

    pub fn translate_point(&self, point: &Point) -> Point {
        Point::new(point.0 + self.0, point.1 + self.1)
    }

    pub fn scale(&self, factor: i32) -> Self {
        Self(self.0 * factor, self.1 * factor)
    }

    pub fn descale(&self, factor: i32) -> Self {
        Self(self.0 / factor, self.1 / factor)
    }
}