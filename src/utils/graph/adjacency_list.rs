use std::hash::Hash;
use std::collections::{HashMap, HashSet};
use std::ops::{Deref, DerefMut};
use super::GraphTraversal;


#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AdjacencyList<N>(HashMap<N, HashSet<N>>)
where
    N: Eq + Hash + Clone;


impl<N: Eq + Hash + Clone> From<HashMap<N, HashSet<N>>> for AdjacencyList<N> {
    fn from(value: HashMap<N, HashSet<N>>) -> Self {
        Self(value)
    }
}

impl<N: Eq + Hash + Clone> Deref for AdjacencyList<N> {
    type Target = HashMap<N, HashSet<N>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<N: Eq + Hash + Clone> DerefMut for AdjacencyList<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<N: Eq + Hash + Clone> AdjacencyList<N> {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn remove_node(&mut self, node: N) {
        self.0.remove(&node);
        for edges in self.0.values_mut() {
            edges.remove(&node);
        }
    }

    pub fn add_undirected_edges(&mut self, node: N, edges: impl Iterator<Item = N>) {
        edges.for_each(|edge| {
            self.0.entry(node.clone()).or_default().insert(edge.clone());
            self.0.entry(edge.clone()).or_default().insert(node.clone());
        });
    }
}

impl<N: Eq + Hash + Clone> GraphTraversal for AdjacencyList<N> {
    type Node = N;

    fn get_neighbors(&self, node: Self::Node) -> impl Iterator<Item = Self::Node> {
        self.get(&node).into_iter().flatten().cloned()
    }
}