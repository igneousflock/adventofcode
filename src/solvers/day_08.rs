use std::collections::VecDeque;

use itertools::Itertools;

use super::Solver;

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
        Some(self.password(0))
    }

    fn part2(&self) -> Option<String> {
        Some(self.password(100000000000000))
        // Some(self.password(1000000000))
    }
}

impl Day08 {
    fn password(&self, start_modifier: usize) -> String {
        let start = self.start + start_modifier;
        let min_len = start + self.len;

        let (iterations, buffer_size) = predicted_iterations(self.seed.len(), start, self.len);

        let mut buffer = Buffer::new_with_capacity(&self.seed, buffer_size, iterations);
        for n in 1.. {
            buffer.extend_n(n);

            if buffer.total_len > min_len {
                break;
            }
        }

        buffer.pw(start, self.len)
    }
}

fn predicted_iterations(seed_len: usize, pw_start: usize, pw_len: usize) -> (usize, usize) {
    // each iteration:
    // - total length grows by n
    // - buf len grows by n - 1
    // - extension length grows by n

    // minimum total_size to contain the password
    let min_len = pw_start + pw_len;

    let mut total_len = seed_len;
    let mut buf_len = seed_len;
    for n in 1.. {
        total_len += n;
        buf_len += n - 1;

        if total_len >= min_len {
            return (n, buf_len);
        }
    }

    panic!()
}

#[derive(Clone, Debug)]
struct Buffer {
    buffer: VecDeque<u8>,
    extension_buffer: Vec<u8>,
    total_len: usize,
}

impl Buffer {
    fn new_with_capacity(bytes: &[u8], cap: usize, extension_cap: usize) -> Self {
        let mut buffer = VecDeque::with_capacity(cap);
        buffer.extend(bytes.iter().copied());

        let total_len = buffer.len();
        Self {
            buffer,
            extension_buffer: Vec::with_capacity(extension_cap),
            total_len,
        }
    }

    fn extend_n(&mut self, n: usize) {
        self.extension_buffer.clear();
        self.extension_buffer
            .extend(self.buffer.range(..n).copied().rev());

        self.buffer.pop_front().unwrap();
        self.buffer.extend(&self.extension_buffer);

        self.total_len += self.extension_buffer.len();
    }

    fn pw(&self, start: usize, len: usize) -> String {
        let pw_start = start - (self.total_len - self.buffer.len());
        self.buffer
            .range(pw_start - 1..pw_start + len - 1)
            .map(|b| *b as char)
            .collect()
    }
}

fn parse_line<T, F: FnOnce(&str) -> T>(line: &str, f: F) -> T {
    line.split_once(": ").map(|(_, val)| f(val)).unwrap()
}
