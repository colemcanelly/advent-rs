use super::{AdjacencyList, GraphTraversal, RectangularGraph};
use std::hash::Hash;
use std::ops::Deref;

/// An adjacency list with a rectangular lattice layout and orthogonal adjacency.
#[derive(Debug, Clone)]
pub struct RectangularAdjacencyList<N>
where
    N: Eq + Hash + Clone,
{
    inner: AdjacencyList<N>,
}

impl<N: Eq + Hash + Clone> Deref for RectangularAdjacencyList<N> {
    type Target = AdjacencyList<N>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<N: Eq + Hash + Clone> RectangularAdjacencyList<N> {
    /// Assumes a complete orthogonal rectangular grid with both dimensions >= 2.
    ///
    /// Does not validate the topology.
    pub fn from_assumed_rectangular(inner: AdjacencyList<N>) -> Self {
        Self { inner }
    }
}

impl<N: Eq + Hash + Clone> GraphTraversal for RectangularAdjacencyList<N> {
    type Node = N;

    fn get_neighbors(&self, node: N) -> impl Iterator<Item = N> {
        self.inner.get_neighbors(node)
    }
}

impl<N: Eq + Hash + Clone> RectangularGraph for RectangularAdjacencyList<N> {
    fn get_corners(&self) -> impl Iterator<Item = N> {
        self.inner
            .iter()
            .filter(|(_, edges)| edges.len() == 2)
            .map(|(node, _)| node.clone())
    }
}
