use std::hash::Hash;
use super::BreadthFirstIter;


pub trait GraphTraversal: Sized {
    /// A graph node, identified by equality and hashing and cloned during traversal.
    type Node: Eq + Hash + Clone;

    /// Returns the nodes reachable from `node` by a single outgoing edge.
    ///
    /// Neighbor order determines traversal order among nodes at the same depth.
    fn get_neighbors(&self, node: Self::Node) -> impl Iterator<Item = Self::Node>;


    /// Traverses reachable nodes breadth-first, yielding `(node, depth)` pairs.
    ///
    /// Starts with `(start, 0)` and visits each node at most once. Depth is the
    /// shortest distance from `start`, measured in edges.
    fn bft_iter<'g>(&'g self, start: Self::Node) -> BreadthFirstIter<'g, Self> {
        BreadthFirstIter::new(self, start)
    }
}