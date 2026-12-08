use itertools::Itertools;

use super::Solver;

/// See day8.txt for a bad explanation.
///
/// I used https://www.reddit.com/r/adventofcode/comments/1yfzghu/2026_day_8_word_pass/ as a
/// hint/starting point but derived the rest of the math by hand.
#[derive(Debug)]
pub struct Day08 {
    seed: Vec<u8>,
    start: usize,
    len: usize,
}

impl Solver for Day08 {
    fn with_input(input: String) -> Self {
        let (seed, start, len) = input.lines().collect_tuple().unwrap();

        let seed = parse_line(seed, |s| s.as_bytes().to_vec());
        let start = parse_line(start, |s| s.parse().unwrap());
        let len = parse_line(len, |len| len.parse().unwrap());

        Self { seed, start, len }
    }

    fn part1(&self) -> Option<String> {
        Some(password(&self.seed, self.start, self.len))
    }

    fn part2(&self) -> Option<String> {
        Some(password(&self.seed, self.start + 100000000000000, self.len))
    }
}

fn password(seed: &[u8], start: usize, len: usize) -> String {
    let s = seed.len();

    (start - 1..start - 1 + len)
        .map(|i| {
            // the group `i` was inserted in
            let mut n_i = n(i, s);
            // index of `i` in group `n`
            let mut k_i = k(i, n_i, s);

            // which char `i` was copied from
            let mut j_i = j(n_i, k_i);

            while j_i >= s {
                n_i = n(j_i, s);
                k_i = k(j_i, n_i, s);
                j_i = j(n_i, k_i);
            }

            seed[j_i] as char
        })
        .collect()
}

/// Calculate the 0-indexed group n that would add the ith character, accounting for seed size s.
///
/// The full extension grows with the Triangle numbers, T(n). i is added in the first group for
/// which T(n+1) > i - s
/// => i - s < T(n+1)
///          < (n+1)(n+2)/2
/// solve for n => n > (sqrt(8(i - s) + 1) - 3) / 2
fn n(i: usize, s: usize) -> usize {
    let sqrt = (8 * (i - s) + 1).isqrt() as isize;
    let n = ((sqrt - 3) / 2) + 1;
    n as usize
}

fn k(i: usize, n: usize, s: usize) -> usize {
    i - t(n) - s
}

fn t(n: usize) -> usize {
    n * (n + 1) / 2
}

fn j(n: usize, k: usize) -> usize {
    2 * n - k
}

fn parse_line<T, F: FnOnce(&str) -> T>(line: &str, f: F) -> T {
    line.split_once(": ").map(|(_, val)| f(val)).unwrap()
}
