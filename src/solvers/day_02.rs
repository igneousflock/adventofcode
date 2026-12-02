use itertools::Itertools;

use super::Solver;

#[derive(Debug)]
pub struct Day02(Program);

impl Solver for Day02 {
    fn with_input(input: String) -> Self {
        Self(Program::parse(input.trim()))
    }

    fn part1(&self) -> Option<String> {
        Some(self.0.distance().to_string())
    }

    fn part2(&self) -> Option<String> {
        let mut counts = [0; 6];
        for wp in self.0.0.iter().copied() {
            counts[(6 - wp as usize) % 6] += 1;
        }

        let mut new_program = Program::with_capacity(self.0.0.len());

        for (pos, count) in counts.iter().enumerate() {
            new_program.bulk_add(Waypoint::from_usize((6 - pos) % 6), *count);
        }

        Some(new_program.distance().to_string())
    }
}

#[derive(Clone, Debug, Default)]
struct Program(Vec<Waypoint>);

impl Program {
    fn with_capacity(cap: usize) -> Self {
        Self(Vec::with_capacity(cap))
    }

    fn parse(input: &str) -> Self {
        let mut program = Vec::with_capacity(input.len());
        program.extend(input.chars().map(Waypoint::from_char));

        Self(program)
    }

    fn distance(&self) -> usize {
        Waypoint::Red.dist_to(self.0[0])
            + self
                .0
                .iter()
                .tuple_windows()
                .map(|(a, b)| a.dist_to(*b))
                .sum::<usize>()
    }

    fn bulk_add(&mut self, wp: Waypoint, count: usize) {
        self.0.extend(std::iter::repeat_n(wp, count));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            other => panic!("invalid char: `{other:?}`"),
        }
    }

    fn from_usize(n: usize) -> Self {
        match n {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            other => panic!("invalid char: `{other:?}`"),
        }
    }

    fn dist_to(self, other: Self) -> usize {
        let this = self as usize;
        let other = other as usize;

        if this >= other {
            6 - (this - other)
        } else {
            other - this
        }
    }
}
