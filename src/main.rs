use std::{
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};

use clap::Parser;
use color_eyre::{
    Section,
    eyre::{Context, Result, bail},
};
use either::Either;
use owo_colors::OwoColorize;

use crate::{
    solutions::{CheckResult, SolutionParts, Solutions},
    solvers::Solver,
};

mod solutions;
mod solvers;
pub mod util;

const INPUT_DIR: &str = "inputs";
const EXAMPLE_DIR: &str = "examples";

macro_rules! solver {
    ($day:ident, $raw_input:ident) => {{
        let (solver, elapsed) = time(|| solvers::$day::with_input($raw_input));
        (Rc::new(solver) as Rc<dyn Solver>, elapsed)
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

    #[clap(long, default_value_os = "solutions.json")]
    solutions_path: PathBuf,

    #[clap(long)]
    accept: bool,
}

impl Args {
    fn key(&self) -> String {
        format!("day_{:02}", self.day)
    }

    fn input(&self) -> Either<String, PathBuf> {
        if let Some(input) = &self.input {
            return Either::Left(input.clone());
        }

        let path = if let Some(example_path) = &self.example_path {
            example_path.clone()
        } else if self.example {
            PathBuf::from(EXAMPLE_DIR).join(format!("{}.txt", self.key()))
        } else {
            PathBuf::from(INPUT_DIR).join(format!("{}.txt", self.key()))
        };

        Either::Right(path)
    }

    fn is_example(&self) -> bool {
        self.example || self.example_path.is_some() || self.input.is_some()
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let args = Args::parse();

    if !(1..=12).contains(&args.day) {
        bail!("invalid day: `{}`", args.day);
    }

    let raw_input = match args.input() {
        Either::Left(input) => input,
        Either::Right(path) => load_input(&path)?,
    };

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
    println!(
        "{} {:#?}",
        "Parsed input in".blue(),
        input_build_time.magenta()
    );
    println!();

    let given_solution = solve(args.day, solver);

    let mut solutions = Solutions::load(args.solutions_path.clone())?;
    if args.accept {
        solutions.overwrite(&args.key(), args.is_example(), given_solution)?;
        println!(
            "{} {}{}",
            "Saved solutions for Day".green(),
            args.day.magenta(),
            if args.is_example() { " (example)" } else { "" }.magenta(),
        );
    } else {
        let accepted_solution = solutions
            .get(&args.key(), args.is_example())
            .unwrap_or_default();
        check(args.day, &accepted_solution, &given_solution);
    }

    Ok(())
}

fn load_input(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
        .wrap_err_with(|| format!("could not open file at `{}`", path.display()))
        .note("Store examples in the `./examples` directory")
        .note("Store inputs in the `./inputs` directory")
        .note("Use `./download-inputs.sh` to fetch your daily puzzle inputs")
}

#[expect(clippy::needless_pass_by_value, reason = "`solver` is a trait object")]
fn solve(day: u32, solver: Rc<dyn Solver>) -> SolutionParts {
    fn _solve<F: FnOnce() -> Option<String>>(f: F) -> Option<String> {
        println!("{}", "----- Output -----".cyan());
        let re = time_solution(f);
        println!("{}", "------------------".cyan());

        if let Some((result, elapsed)) = re {
            println!("{} {}", "Solution:".blue(), result.green().bold());
            println!("{} {:#?}", "Took".blue(), elapsed.magenta());
            Some(result)
        } else {
            println!("{}", "Not solved".red().bold());
            None
        }
    }

    println!(
        "{} {} {} {}{}",
        "Day".blue(),
        day.magenta(),
        "Part".blue(),
        1.magenta(),
        ":".blue(),
    );
    let part1 = _solve(|| solver.part1());
    println!();

    println!(
        "{} {} {} {}{}",
        "Day".blue(),
        day.magenta(),
        "Part".blue(),
        2.magenta(),
        ":".blue(),
    );
    let part2 = _solve(|| solver.part2());
    println!();

    SolutionParts { part1, part2 }
}

fn check(day: u32, accepted: &SolutionParts, given: &SolutionParts) {
    let (part1_check, part2_check) = accepted.check(given);

    let mut needs_acceptance = false;
    for (part, check) in [(1, part1_check), (2, part2_check)] {
        match check {
            CheckResult::NewSolution => {
                println!(
                    "{} {} {} {} {}",
                    "Day".yellow(),
                    day.magenta(),
                    "Part".yellow(),
                    part.magenta(),
                    "does not have an accepted solution".yellow(),
                );
                needs_acceptance = true;
            }
            CheckResult::Different => {
                println!(
                    "{} {} {} {} {}",
                    "Day".red(),
                    day.magenta(),
                    "Part".red(),
                    part.magenta(),
                    "differs from previously accepted solution".red(),
                );

                needs_acceptance = true;
            }
            _ => (),
        }
    }

    if needs_acceptance {
        println!(
            "{}",
            "Re-run with `--accept` to save the current solutions".yellow()
        );
    }
}

fn time<T, F: FnOnce() -> T>(f: F) -> (T, Duration) {
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}

fn time_solution<T, F: FnOnce() -> Option<T>>(f: F) -> Option<(T, Duration)> {
    let (result, elapsed) = time(f);
    result.map(|r| (r, elapsed))
}
