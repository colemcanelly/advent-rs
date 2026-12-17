use std::collections::{HashMap, HashSet};

use super::{BreadthFirstIter, GraphTraversal, RectangularGraph};

pub struct GridCoordinateIter<'g, G>
where
    G: GraphTraversal + RectangularGraph,
{
    graph: &'g G,
    bfs: BreadthFirstIter<'g, G>,
    coords: HashMap<G::Node, [u32; 2]>,
    occupied: HashSet<[u32; 2]>,
}
impl<'g, G: GraphTraversal> GridCoordinateIter<'g, G>
where
    G: GraphTraversal + RectangularGraph,
{
    pub fn new(graph: &'g G) -> Self {
        let corner = graph.get_corners().next().expect("Should be corners");

        Self {
            graph,
            bfs: graph.bft_iter_with_depth(corner),
            coords: HashMap::new(),
            occupied: HashSet::new(),
        }
    }
}

impl<'g, G> Iterator for GridCoordinateIter<'g, G>
where
    G: GraphTraversal + RectangularGraph,
{
    type Item = (G::Node, [u32; 2]);

    fn next(&mut self) -> Option<Self::Item> {
        let (node, depth) = self.bfs.next()?;

        let point = match depth {
            0 => [0, 0],
            1 => [[1, 0], [0, 1]]
                .iter()
                .find(|&point| !self.occupied.contains(point))
                .copied()
                .expect("Depth cannot be 1 with both points occupied"),
            _ => {
                let mut parents = self
                    .graph
                    .get_neighbors(node.clone())
                    .filter_map(|adj| self.coords.get(&adj).copied());

                let [x1, y1] = parents
                    .next()
                    .expect("Any connected node will have at least 1 connected parent");

                if let Some([x2, y2]) = parents.next() {
                    [x1.max(x2), y1.max(y2)]
                } else {
                    if y1 == 0 { [x1 + 1, 0] } else { [0, y1 + 1] }
                }
            }
        };

        self.coords.insert(node.clone(), point);
        self.occupied.insert(point);

        Some((node, point.into()))
    }
}
