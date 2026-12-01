use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use clap::Parser;
use color_eyre::eyre::{Context, Result, bail};

use crate::solvers::Solver;

mod solvers;

const INPUT_DIR: &str = "inputs";
const EXAMPLE_DIR: &str = "examples";

macro_rules! solver {
    ($day:ident, $raw_input:ident) => {{
        let (solver, elapsed) = time(|| solvers::$day::with_input($raw_input));
        (Box::new(solver) as Box<dyn Solver>, elapsed)
    }};
}

#[derive(Debug, Clone, Parser)]
pub struct Args {
    day: u32,

    #[clap(long, group = "source")]
    example: bool,
    #[clap(long, group = "source")]
    example_path: Option<PathBuf>,
    #[clap(long, group = "source")]
    input: Option<String>,
}

impl Args {
    fn load_input(&self) -> Result<String> {
        let input = if let Some(example_path) = &self.example_path {
            std::fs::read_to_string(example_path).wrap_err_with(|| {
                format!("example file does not exist: `{}`", example_path.display())
            })?
        } else if self.example {
            let input_path = PathBuf::from(EXAMPLE_DIR).join(format!("day_{:02}.txt", self.day));
            std::fs::read_to_string(&input_path).wrap_err_with(|| {
                format!("example file does not exist: `{}`", input_path.display())
            })?
        } else if let Some(input) = &self.input {
            input.clone()
        } else {
            let input_path = PathBuf::from(INPUT_DIR).join(format!("day_{:02}.txt", self.day));
            std::fs::read_to_string(&input_path).wrap_err_with(|| {
                format!("input file does not exist: `{}`", input_path.display())
            })?
        };

        Ok(input)
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let args = Args::parse();

    let raw_input = args.load_input()?;

    let (solver, input_build_time) = match args.day {
        1 => solver!(Day01, raw_input),
        2 => solver!(Day02, raw_input),
        3 => solver!(Day03, raw_input),
        4 => solver!(Day04, raw_input),
        5 => solver!(Day05, raw_input),
        6 => solver!(Day06, raw_input),
        7 => solver!(Day07, raw_input),
        8 => solver!(Day08, raw_input),
        9 => solver!(Day09, raw_input),
        10 => solver!(Day10, raw_input),
        11 => solver!(Day11, raw_input),
        12 => solver!(Day12, raw_input),
        _ => bail!("invalid day: `{}`", args.day),
    };
    println!("Parsed input int {input_build_time:#?}");

    let (part1, elapsed) = time(|| solver.part1());
    println!("Day {} Part 1:", args.day);
    println!("{part1}");
    println!("Took {elapsed:#?}");

    println!();

    let (part2, elapsed) = time(|| solver.part2());
    println!("Day {} Part 2:", args.day);
    println!("{part2}");
    println!("Took {elapsed:#?}");

    Ok(())
}

fn time<T, F: FnOnce() -> T>(f: F) -> (T, Duration) {
    let start = Instant::now();
    let input = f();
    (input, start.elapsed())
}
