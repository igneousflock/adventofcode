#![allow(clippy::unwrap_used)]

use std::{fmt::Debug, rc::Rc};

pub trait Solver: Debug {
    fn with_input(input: String) -> Self
    where
        Self: Sized;

    fn part1(&self) -> Option<String> {
        None
    }

    fn part2(&self) -> Option<String> {
        None
    }
}

/// Constructs a day's solver from its raw input.
pub type Builder = fn(String) -> Rc<dyn Solver>;

fn build<S: Solver + 'static>(input: String) -> Rc<dyn Solver> {
    Rc::new(S::with_input(input))
}

/// Declares each day's module and generates [`builder`] to look them up.
macro_rules! days {
    ($($day:literal => $module:ident::$ty:ident),* $(,)?) => {
        $(mod $module;)*

        /// The constructor for `day`'s solver, or `None` if there isn't one.
        pub fn builder(day: u32) -> Option<Builder> {
            let builder: Builder = match day {
                $($day => build::<$module::$ty>,)*
                _ => return None,
            };
            Some(builder)
        }
    };
}

days! {
    1 => day_01::Day01,
    2 => day_02::Day02,
    3 => day_03::Day03,
    4 => day_04::Day04,
    5 => day_05::Day05,
    6 => day_06::Day06,
    7 => day_07::Day07,
    8 => day_08::Day08,
    9 => day_09::Day09,
    10 => day_10::Day10,
    11 => day_11::Day11,
    12 => day_12::Day12,
}
