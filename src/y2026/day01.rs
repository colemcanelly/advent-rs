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
        let mut min_heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::with_capacity(k + 1);
    
        for (num, freq) in freq_map {
            min_heap.push(Reverse((*freq, *num)));
            if min_heap.len() > k {
                min_heap.pop();
            }
        }
    
        let topn: Vec<usize> = min_heap
            .into_iter()
            .map(|Reverse((_freq, num))| num)
            .collect();

        Ok(topn.iter().product::<usize>())
    }

    fn part2(freq_map: &Self::Input<'_>) -> Result<impl Answer> {
        let k = 3;
        let mut min_heap: BinaryHeap<(usize, usize)> = BinaryHeap::with_capacity(k + 1);
    
        for (num, freq) in freq_map {
            min_heap.push((*freq, *num));
            if min_heap.len() > k {
                min_heap.pop();
            }
        }
    
        let topn: Vec<usize> = min_heap
            .into_iter()
            .map(|(_freq, num)| num)
            .collect();

        Ok(topn.iter().product::<usize>())
    }
}