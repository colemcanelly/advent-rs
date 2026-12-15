use std::collections::HashMap;

use advent::graph::{RectangularAdjacencyList, RectangularGraph};
use advent::parsing::Parse;
use elfcode::prelude::*;
use nalgebra::{Affine2, Matrix3, Point2};

pub struct Day06;

#[cfg(test)]
mod data {
    use nalgebra::Point2;

    pub const TARGET: u32 = 7;
    pub const DST: [Point2<u32>; 3] = [
        Point2::new(11, 20),
        Point2::new(10, 22),
        Point2::new(12, 20),
    ];
}

#[cfg(not(test))]
mod data {
    use nalgebra::Point2;

    pub const TARGET: u32 = 2026;
    pub const DST: [Point2<u32>; 3] = [
        Point2::new(47, 30),
        Point2::new(29, 59),
        Point2::new(56, 35),
    ];
}

impl Solution for Day06 {
    type Input<'a> = RectangularAdjacencyList<u32>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(RectangularAdjacencyList::from_assumed_rectangular(
            raw.parse_to_adj_list(&['-', ','])?,
        ))
    }

    fn part1(graph: &Self::Input<'_>) -> Result<impl Answer> {
        let coord = (graph.len().isqrt() as u32 - 1) / 2;
        let (center, _) = graph
            .grid_coord_iter()
            .find(|(_, point)| *point == [coord, coord])
            .ok_or(std::io::Error::other("Can't find center"))?;

        Ok(center)
    }

    fn part2(graph: &Self::Input<'_>) -> Result<impl Answer> {
        let points: HashMap<_, _> = graph
            .grid_coord_iter()
            .filter(|(n, _)| [1, 2, 3, data::TARGET].contains(n))
            .take(4)
            .map(|(n, point)| (n, Point2::from(point)))
            .collect();

        let src = [
            points.get(&1).unwrap().cast(),
            points.get(&2).unwrap().cast(),
            points.get(&3).unwrap().cast(),
        ];

        let transform = solve_affine(src, data::DST).expect("Trasform matrix is found");
        let target_point = transform * points.get(&data::TARGET).unwrap().cast();

        let p_u32: Point2<u32> = Point2::from(target_point.coords.map(|v| v.round() as u32));
        let mut str = p_u32.to_string();
        str.retain(|c| !['{', '}', ' '].contains(&c));
        Ok(str)
    }
}

fn solve_affine(src: [Point2<u32>; 3], dst: [Point2<u32>; 3]) -> Option<Affine2<f64>> {
    let x = Matrix3::from_columns(&src.map(|p| p.cast::<f64>().to_homogeneous()));
    let y = Matrix3::from_columns(&dst.map(|p| p.cast::<f64>().to_homogeneous()));

    x.try_inverse()
        .map(|x_inv| Affine2::from_matrix_unchecked(y * x_inv))
}
