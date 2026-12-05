//! Geometry utilities (points, directions, transformations)
//!
//! Future additions:
//! - Point type with arithmetic
//! - Direction enum
//! - Distance calculations
//! - Grid utilities


mod coordinate;
mod point;
mod kdtree;

pub use point::*;
pub use kdtree::*;