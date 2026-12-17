


use std::collections::HashSet;
use super::GraphTraversal;


pub struct DepthFirstIter<'g, G>
where
    G: GraphTraversal
{
    graph: &'g G,
    stack: Vec<(G::Node, usize)>,
    known: HashSet<G::Node>,
}

impl<'g, G> DepthFirstIter<'g, G>
where
    G: GraphTraversal,
{
    pub fn new(graph: &'g G, start: G::Node) -> Self {
        let mut stack = vec![];
        let mut known = HashSet::new();

        known.insert(start.clone());
        stack.push((start, 0));

        Self {
            graph,
            stack,
            known,
        }
    }
}

impl<'g, G> Iterator for DepthFirstIter<'g, G>
where
    G: GraphTraversal,
{
    type Item = (G::Node, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let (current, depth) = self.stack.pop()?;

        self
            .graph
            .get_neighbors(current.clone())
            .filter(|adj| self.known.insert(adj.clone()))
            .for_each(|adj| self.stack.push((adj, depth + 1)));

        Some((current, depth))
    }
}