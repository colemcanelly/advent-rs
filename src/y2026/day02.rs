use elfcode::prelude::*;

use itertools::Itertools;

use advent::arithmetic::OneBasedMod;
use advent::collections::IntoFrequencyMap;

pub struct Day02;

impl Solution for Day02 {
    type Input<'a> = Vec<Waypoint>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(raw
            .trim()
            .chars()
            .map(Into::into)
            .collect()
        )
    }

    fn part1(program: &Self::Input<'_>) -> Result<impl Answer> {
        let position = program
            .iter()
            .fold(0, |acc, &point| acc + point.distance(acc));

        Ok(position)
    }

    fn part2(program: &Self::Input<'_>) -> Result<impl Answer> {
        let freq_map = program.into_frequency_map();

        let position = freq_map
            .keys()
            .sorted()
            .rev()
            .fold(0, |acc, &point| {
                let diff = point.distance(acc);
                let count = freq_map.get(point).unwrap_or(&0);
                acc + diff + (6 * (count - 1) as i32)
            });

        Ok(position)
    }
}



#[repr(i32)]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Waypoint {
    Orange = 1,
    Yellow,
    Green,
    Blue,
    Violet,
    #[default]
    Red,
}

impl From<char> for Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Invalid waypoint character: {}", c),
        }
    }
}


impl Waypoint {
    pub fn distance(&self, current: i32) -> i32 {
        let target = *self as i32;
        (target - current).one_based_mod(6)
    }
}