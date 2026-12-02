use std::path::PathBuf;

use aoc::{solutions::Solutions, solvers};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

/// Benchmarks every day that has an accepted (non-example) solution in
/// `solutions.json`, using that day's real input from `inputs/`.
fn criterion_benchmark(c: &mut Criterion) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let solutions =
        Solutions::load(root.join("solutions.json")).expect("could not load solutions.json");

    for day in 1.. {
        let Some(build) = solvers::builder(day) else {
            break;
        };

        let key = format!("day_{day:02}");
        let Some(parts) = solutions.get(&key, false) else {
            continue;
        };

        let input_path = root.join("inputs").join(format!("{key}.txt"));
        let input = std::fs::read_to_string(&input_path)
            .unwrap_or_else(|e| panic!("could not read `{}`: {e}", input_path.display()));

        let mut group = c.benchmark_group(&key);

        // `with_input` consumes its input, so each iteration gets a fresh copy;
        // the clone happens in the untimed setup closure.
        group.bench_function("with_input", |b| {
            b.iter_batched(|| input.clone(), build, BatchSize::SmallInput);
        });

        let solver = build(input);
        if parts.part1.is_some() {
            group.bench_function("part1", |b| b.iter(|| solver.part1()));
        }
        if parts.part2.is_some() {
            group.bench_function("part2", |b| b.iter(|| solver.part2()));
        }

        group.finish();
    }
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
