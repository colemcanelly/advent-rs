use crate::collections::SplitFirstIter;
use crate::graph::AdjacencyList;
use std::hash::Hash;

pub fn parse<D>(raw: &str, delim: &[char]) -> Result<AdjacencyList<D>, D::Err>
where
    D: std::str::FromStr + Eq + Hash + Clone,
{
    raw.lines()
        .try_fold(AdjacencyList::new(), |mut graph, line| {
            let (node, edges) = line
                .trim()
                .split(delim)
                .map(|n| n.parse::<D>())
                .split_first()
                .expect("str::split always yields at least one item");

            let node = node?;
            let edges = edges.collect::<Result<Vec<_>, _>>()?;

            graph.add_undirected_edges(node.clone(), edges.into_iter());

            Ok(graph)
        })
}
