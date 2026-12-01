use elfcode::prelude::*;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub struct Day01;

impl Solution for Day01 {
    type Input<'a> = HashMap<usize, usize>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        let nums: Vec<usize> = raw
            .lines()
            .map(|line| line.parse().unwrap())
            .collect();

        let freq_map = nums
            .into_iter()
            .fold(HashMap::new(), |mut acc, n| {
                *acc.entry(n).or_insert(0) += 1;
                acc
            });

        Ok(freq_map)
    }

    fn part1(freq_map: &Self::Input<'_>) -> Result<impl Answer> {
        let k = 3;
        let soln: usize = freq_map
            .iter()
            .fold(BinaryHeap::with_capacity(k + 1), |mut acc, (&num, &freq)| {
                acc.push(Reverse((freq, num)));
                (acc.len() > k).then(|| acc.pop());
                acc
            })
            .into_iter()
            .map(|Reverse((_freq, num))| num)
            .product();
        Ok(soln)
    }

    fn part2(freq_map: &Self::Input<'_>) -> Result<impl Answer> {
        let k = 3;
        let soln: usize = freq_map
            .iter()
            .fold(BinaryHeap::with_capacity(k + 1), |mut acc, (&num, &freq)| {
                acc.push((freq, num));
                (acc.len() > k).then(|| acc.pop());
                acc
            })
            .into_iter()
            .map(|(_freq, num)| num)
            .product();
        Ok(soln)
    }
}