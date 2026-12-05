use elfcode::prelude::*;

use advent::geometry::{KdTree2D, Point};


pub struct Grid {
    side: i32,
    points: Vec<Point>,
    grid: KdTree2D<Point>,
}


pub struct Day03;

impl Solution for Day03 {
    type Input<'a> = Grid;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        let points = raw
            .lines()
            .enumerate()
            .map(|(row, s)| s
                .chars()
                .enumerate()
                .filter_map(move |(col, c)| (c == '#').then_some(Point::new(row as i32, col as i32)))
            )
            .flatten()
            .collect::<Vec<_>>();


        Ok(Grid {
            side: raw.lines().count() as i32,
            points: points.clone(),
            grid: KdTree2D::new(points)
        })
    }

    fn part1(Grid { side: size, points, grid }: &Self::Input<'_>) -> Result<impl Answer> {
        let count: usize = points
            .iter()
            .map(|p| {
                let row_end = Point::new(p.0, size - 1);

                grid
                    .range(p, &row_end)
                    .iter()
                    .filter(|check| *check != p)
                    .filter(|check| check_square(grid, p, *check))
                    .count()
            })
            .sum();

        Ok(count)
    }

    fn part2(Grid { side: size, points, grid }: &Self::Input<'_>) -> Result<impl Answer> {
        let grid_end = Point::new(size - 1, size - 1);

        let count: usize = points
            .iter()
            .map(|p| grid
                .range(p, &grid_end)
                .iter()
                .filter(|check| *check != p)
                .filter(|Point(_, col)| *col != p.1)
                .filter(|check| check_square(grid, p, *check))
                .count()
            ).sum();
        
        Ok(count)
    }
}



fn check_square(grid: &KdTree2D<Point>, p1: &Point, p2: &Point) -> bool {
    let square_vector = p1.vector_between(p2).rotate_90();
    let p3 = square_vector.translate_point(p1);
    let p4 = square_vector.translate_point(p2);

    grid.contains(&p3) && grid.contains(&p4)
}