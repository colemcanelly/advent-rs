//! Parsing utilities for common patterns
//!
//! Future additions:
//! - Grid parsing
//! - Number extraction
//! - Coordinate parsing

mod adjacency_list;

use crate::graph::AdjacencyList;


pub trait Parse: AsRef<str> {
    fn parse_to_adj_list<D>(&self, delim: &[char]) -> Result<AdjacencyList<D>, D::Err>
    where
        D: std::str::FromStr + Eq + std::hash::Hash + Clone
    {
        adjacency_list::parse(self.as_ref(), delim)
    }
}

impl<S: AsRef<str>> Parse for S {}