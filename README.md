# Advent of Code 2026

This repo contains my solutions to the [Advent of Code](https://adventofcode.com/2026) challenges for 2026, written in Rust.

Solutions to the 2025 puzzles are on the `2025` branch. This year's are on the `2026` and `main` branches. `main` will only contain the test runner and the solution to day 1 as an example. `2026` will have the rest of the solutions. Feel free to fork and use this harness for yourself. I may update the harness as the month goes on to fix bugs and and QoL features.

## Usage

- Place examles in the `examples/` directory.
- Place your personal puzzle inputs in the appropriate file in the `inputs/` directory.
- Implement the `part1` and `part2` `Solver` trait methods for the current day.
- Run `just example <DAY>` (or `cargo run --release -- <DAY> --example`) to test your solution against the examples.
- Similarly, use `just run <DAY>` to test against your personal input.
- Once you've verified your solution, run `just run-accept <DAY>` to save it and receive a warning if it breaks later.

See `justfile` or run `cargo run -- --help` for more options.

