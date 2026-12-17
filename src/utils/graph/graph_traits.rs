use std::hash::Hash;

use super::BreadthFirstIter;
use super::DepthFirstIter;
use super::GridCoordinateIter;


pub trait GraphTraversal: Sized {
    /// A graph node, identified by equality and hashing and cloned during traversal.
    type Node: Eq + Hash + Clone;

    /// Returns the nodes reachable from `node` by a single outgoing edge.
    ///
    /// Neighbor order determines traversal order among nodes at the same depth.
    fn get_neighbors(&self, node: Self::Node) -> impl Iterator<Item = Self::Node>;


    /// Traverses reachable nodes breadth-first, yielding `node` names.
    ///
    /// Starts with `(start, 0)` and visits each node at most once. Depth is the
    /// shortest distance from `start`, measured in edges.
    fn bft_iter(&self, start: Self::Node) -> impl Iterator<Item = Self::Node>  {
        DepthFirstIter::new(self, start).map(|(node, _)| node)

    }

    /// Traverses reachable nodes breadth-first, yielding `(node, depth)` pairs.
    ///
    /// Starts with `(start, 0)` and visits each node at most once. Depth is not garunteed
    /// to be the shortest distance from `start`, measured in edges.
    fn bft_iter_with_depth(&self, start: Self::Node) -> BreadthFirstIter<'_, Self> {
        BreadthFirstIter::new(self, start)
    }

    fn dft_iter(&self, start: Self::Node) -> impl Iterator<Item = Self::Node> {
        DepthFirstIter::new(self, start).map(|(node, _)| node)
    }

    /// Traverses reachable nodes depth-first, yielding `(node, depth)` pairs.
    ///
    /// Starts with `(start, 0)` and visits each node at most once. Depth is not garunteed
    /// to be the shortest distance from `start`, measured in edges.
    fn dft_iter_with_depth(&self, start: Self::Node) -> impl Iterator<Item = (Self::Node, usize)> {
        DepthFirstIter::new(self, start)
    }
}

/// A graph with a rectangular lattice layout with orthogonal adjacency.
pub trait RectangularGraph: GraphTraversal {

    /// Returns the corner nodes of the graph.
    fn get_corners(&self) -> impl Iterator<Item = Self::Node>;

    /// Returns an iterator over the graph's nodes and their grid coordinates.
    fn grid_coord_iter(&self) -> GridCoordinateIter<'_, Self> {
        GridCoordinateIter::new(self)
    }
}