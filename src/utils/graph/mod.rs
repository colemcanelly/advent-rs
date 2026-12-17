//! Graph algorithms (BFS, DFS, Dijkstra, etc.)
//!
//! Future additions:
//! - BFS template
//! - DFS template
//! - Dijkstra's algorithm
//! - Topological sort


mod bfs;
mod dfs;
mod grid_coordinates;
mod rectangular;
mod graph_traits;
mod adjacency_list;

pub use bfs::BreadthFirstIter;
pub use dfs::DepthFirstIter;
pub use grid_coordinates::GridCoordinateIter;
pub use graph_traits::{GraphTraversal, RectangularGraph};
pub use adjacency_list::AdjacencyList;
pub use rectangular::RectangularAdjacencyList;