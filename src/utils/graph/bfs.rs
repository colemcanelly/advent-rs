


use std::collections::{HashSet, VecDeque};
use super::GraphTraversal;


pub struct BreadthFirstIter<'g, G>
where
    G: GraphTraversal
{
    graph: &'g G,
    queue: VecDeque<(G::Node, usize)>,
    known: HashSet<G::Node>,
}

impl<'g, G> BreadthFirstIter<'g, G>
where
    G: GraphTraversal,
{
    pub fn new(graph: &'g G, start: G::Node) -> Self {
        let mut queue = VecDeque::new();
        let mut known = HashSet::new();

        known.insert(start.clone());
        queue.push_back((start, 0));

        Self {
            graph,
            queue,
            known,
        }
    }
}

impl<'g, G> Iterator for BreadthFirstIter<'g, G>
where
    G: GraphTraversal,
{
    type Item = (G::Node, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let (current, depth) = self.queue.pop_front()?;

        self
            .graph
            .get_neighbors(current.clone())
            .filter(|adj| self.known.insert(adj.clone()))
            .for_each(|adj| self.queue.push_back((adj, depth + 1)));

        Some((current, depth))
    }
}