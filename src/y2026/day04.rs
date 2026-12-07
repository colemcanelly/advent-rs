use elfcode::prelude::*;


use core::panic;
use std::hash::Hash;

use advent::collections::{WildcardPattern, WildcardSequence};


pub struct Day04;

impl Solution for Day04 {
    type Input<'a> = Vec<Vec<Color>>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(raw
            .lines()
            .map(|line| line
                .chars()
                .map(Into::into)
                .collect()
            )
            .collect()
        )
    }

    fn part1(barcodes: &Self::Input<'_>) -> Result<impl Answer> {
        Ok(barcodes
            .iter()
            .map(|barcode| barcode.minimum_period_with_wildcard())
            .sum::<usize>())
    }
    
    fn part2(segments: &Self::Input<'_>) -> Result<impl Answer> {
        Ok(segments.concat().minimum_period_with_wildcard())
    }
}


#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl WildcardPattern for Color {
    fn is_wildcard(&self) -> bool {
        *self == Color::Unknown
    }
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        match c {
            '?' => Color::Unknown,
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid color character: {}", c),
        }
    }
}