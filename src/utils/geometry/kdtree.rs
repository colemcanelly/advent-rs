use super::coordinate::Coord;


pub trait KdPoint<const K: usize>: Copy + PartialEq {
    type Scalar: Coord;
    fn coords(&self) -> &[Self::Scalar; K];

    #[inline]
    fn get_coord(&self, axis: usize) -> Self::Scalar {
        self.coords()[axis]
    }
    
    #[inline]
    fn get_coord_by_depth(&self, depth: usize) -> Self::Scalar {
        self.get_coord(depth % K)
    }

    fn within_bounds(&self, min: &Self, max: &Self) -> bool {
        self
            .coords()
            .iter()
            .zip(min.coords().iter())
            .zip(max.coords().iter())
            .map(|((x, y), z)| (x, y, z))
            .all(|(p, min, max)| min <= p && p <= max)

    }
}

// Also works out-of-the-box for raw arrays of any dimension K
impl<C: Coord, const K: usize> KdPoint<K> for [C; K] {
    type Scalar = C;

    #[inline]
    fn coords(&self) -> &[C; K] {
        self
    }
}


pub type KdTree2D<P> = KdTree<P, 2>;
pub type KdTree3D<P> = KdTree<P, 3>;

pub struct KdTree<P: KdPoint<K>, const K: usize> {
    nodes: Vec<Option<P>>,
}

impl<P, const K: usize> KdTree<P, K>
where
    P: KdPoint<K>,
{
    /// Builds a balanced 2D k-d tree in *O*(*n* log *n*) time.
    pub fn new(mut points: Vec<P>) -> Self {
        if points.is_empty() {
            return Self { nodes: Vec::new() };
        }

        let capacity = (points.len() + 1).next_power_of_two() - 1;
        let mut nodes = vec![None; capacity];

        Self::build(&mut points, &mut nodes, 0, 0);
        Self { nodes }
    }

    fn build(slice: &mut [P], nodes: &mut [Option<P>], idx: usize, depth: usize) {
        if slice.is_empty() || idx >= nodes.len() {
            return;
        }

        let mid = slice.len() / 2;
        let (left, median, right) = slice.select_nth_unstable_by_key(mid, |p| p.get_coord_by_depth(depth));

        nodes[idx] = Some(*median);

        Self::build(left, nodes, left_child(idx), depth + 1);
        Self::build(right, nodes, right_child(idx), depth + 1);
    }

    /// Checks if a specific P exists in the tree in O(log N) average time.
    pub fn contains(&self, target: &P) -> bool {
        self.contains_recursive(target, 0, 0)
    }

    fn contains_recursive(&self, target: &P, idx: usize, depth: usize) -> bool {
        let Some(node) = self.nodes.get(idx).copied().flatten() else {
            return false;
        };

        if node == *target {
            return true;
        }

        let target_coord = target.get_coord_by_depth(depth);
        let node_coord = node.get_coord_by_depth(depth);

        if target_coord < node_coord {
            self.contains_recursive(target, left_child(idx), depth + 1)
        } else if target_coord > node_coord {
            self.contains_recursive(target, right_child(idx), depth + 1)
        } else {
            self.contains_recursive(target, left_child(idx), depth + 1)
            || self.contains_recursive(target, right_child(idx), depth + 1)
        }
    }

    /// Returns all points within the inclusive bounding box [min, max].
    pub fn range(&self, min: &P, max: &P) -> Vec<P> {
        self.range_recurisve(min, max, 0, 0)
    }

    fn range_recurisve(
        &self,
        min: &P,
        max: &P,
        idx: usize,
        depth: usize,
    ) -> Vec<P> {
        let mut results = Vec::new();
        let Some(node) = self.nodes.get(idx).copied().flatten() else {
            return results;
        };

        // 1. Check if current node is inside the query box
        if node.within_bounds(min, max) {
            results.push(node);
        }

        let node_coord = node.get_coord_by_depth(depth);
        let min_coord = min.get_coord_by_depth(depth);
        let max_coord = max.get_coord_by_depth(depth);

        if min_coord <= node_coord {
            results.extend(self.range_recurisve(min, max, left_child(idx), depth + 1));
        }
        if max_coord >= node_coord {
            results.extend(self.range_recurisve(min, max, right_child(idx), depth + 1));
        }
        results
    }
}


fn left_child(idx: usize) -> usize {
    2 * idx + 1
}

fn right_child(idx: usize) -> usize {
    2 * idx + 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::point::Point;

    #[test]
    fn test_contains() {
        let points = vec![
            Point::new(1, 2),
            Point::new(3, 4),
            Point::new(5, 6),
        ];
        let tree = KdTree::new(points);
        assert!(tree.contains(&Point::new(1, 2)));
        assert!(tree.contains(&Point::new(3, 4)));
        assert!(tree.contains(&Point::new(5, 6)));
        assert!(!tree.contains(&Point::new(7, 8)));
    }


    #[test]
    fn test_range_query() {
        let points = vec![
            Point::new(1, 2),
            Point::new(3, 4),
            Point::new(5, 6),
        ];
        let tree = KdTree::new(points);
        let results = tree.range(&Point::new(2, 3), &Point::new(5, 6));
        assert!(results.contains(&Point::new(3, 4)));
        assert!(results.contains(&Point::new(5, 6)));
        assert!(!results.contains(&Point::new(1, 2)));
    }
}