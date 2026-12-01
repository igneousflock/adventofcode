#![allow(clippy::unwrap_used)]

use std::fmt::Debug;

pub trait Solver: Debug {
    fn with_input(input: String) -> Self
    where
        Self: Sized;

    fn part1(&self) -> String {
        "part 1 not solved".to_string()
    }

    fn part2(&self) -> String {
        "part 2 not solved".to_string()
    }
}

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;
mod day_12;

pub use day_01::Day01;
pub use day_02::Day02;
pub use day_03::Day03;
pub use day_04::Day04;
pub use day_05::Day05;
pub use day_06::Day06;
pub use day_07::Day07;
pub use day_08::Day08;
pub use day_09::Day09;
pub use day_10::Day10;
pub use day_11::Day11;
pub use day_12::Day12;
