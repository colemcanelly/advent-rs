use elfcode::prelude::*;
use advent::collections::{IntoFrequencyMap, FrequencyMapExt};

pub struct Day01;

impl Solution for Day01 {
    type Input<'a> = Vec<usize>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        raw.lines()
            .map(|line| line.parse().map_err(Into::into))
            .collect()
    }

    fn part1(nums: &Self::Input<'_>) -> Result<impl Answer> {
        Ok(nums
            .into_frequency_map()
            .k_most_common(3)
            .into_iter()
            .product::<usize>()
        )
    }

    fn part2(nums: &Self::Input<'_>) -> Result<impl Answer> {
        Ok(nums
            .into_frequency_map()
            .k_least_common(3)
            .into_iter()
            .product::<usize>()
        )
    }
}