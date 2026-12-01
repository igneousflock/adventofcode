use std::{num::ParseIntError, str::FromStr};

use itertools::Itertools;

use super::Solver;

#[derive(Debug)]
pub struct Day01 {
    counts: Vec<(Id, usize)>,
}

impl Solver for Day01 {
    fn with_input(input: String) -> Self {
        let counts = input
            .lines()
            .map(|l| l.parse().unwrap())
            .counts()
            .into_iter()
            .sorted_unstable_by_key(|(_, count)| *count)
            .collect_vec();

        Self { counts }
    }

    fn part1(&self) -> Option<String> {
        let result = self
            .counts
            .iter()
            .rev()
            .take(3)
            .map(|(id, _)| id.0)
            .product::<u32>()
            .to_string();

        Some(result)
    }

    fn part2(&self) -> Option<String> {
        let result = self
            .counts
            .iter()
            .take(3)
            .map(|(id, _)| id.0)
            .product::<u32>()
            .to_string();

        Some(result)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Id(u32);

impl FromStr for Id {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(u32::from_str(s)?))
    }
}
