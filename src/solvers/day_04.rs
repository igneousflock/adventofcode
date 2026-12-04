use std::fmt::Display;

use itertools::Itertools;

use super::Solver;

#[derive(Debug)]
pub struct Day04(Vec<Barcode>, Barcode);

impl Solver for Day04 {
    fn with_input(input: String) -> Self {
        let individual_codes = input.lines().map(Barcode::from_line).collect_vec();

        let all_instrs = individual_codes.iter().fold(
            Vec::<Option<Instr>>::with_capacity(input.len() - individual_codes.len()),
            |mut instrs, code| {
                instrs.extend(&code.0);
                instrs
            },
        );

        Self(individual_codes, Barcode(all_instrs))
    }

    fn part1(&self) -> Option<String> {
        let cost = self
            .0
            .iter()
            .map(Barcode::min_length)
            .sum::<usize>()
            .to_string();

        Some(cost)
    }

    fn part2(&self) -> Option<String> {
        Some(self.1.min_length().to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Instr {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Instr {
    fn from_char(c: char) -> Option<Self> {
        let i = match c {
            '?' => return None,
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            _ => panic!("invalid char: {c:?}"),
        };
        Some(i)
    }
}

#[derive(Clone, Debug)]
struct Barcode(Vec<Option<Instr>>);

impl Barcode {
    fn from_line(line: &str) -> Self {
        Self(line.chars().map(Instr::from_char).collect())
    }

    fn min_length(&self) -> usize {
        // re-use this vec to avoid a bazillion allocations
        let mut instrs = Vec::with_capacity(self.0.len());

        (1..self.0.len())
            .find(|n| {
                // reset the reused instruction list
                instrs.clear();
                instrs.extend(std::iter::repeat_n(None, *n));

                for chunk in self.0.chunks(*n) {
                    for (i, instr) in chunk
                        .iter()
                        .enumerate()
                        .filter_map(|(i, maybe_instr)| maybe_instr.map(|instr| (i, instr)))
                    {
                        if instrs[i].is_some_and(|prev| prev != instr) {
                            return false;
                        } else {
                            instrs[i] = Some(instr);
                        }
                    }
                }

                true
            })
            .unwrap_or(self.0.len())
    }
}

impl Display for Instr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instr::R => 'r',
            Instr::O => 'o',
            Instr::Y => 'y',
            Instr::G => 'g',
            Instr::B => 'b',
            Instr::V => 'v',
        }
        .fmt(f)
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in &self.0 {
            match i {
                Some(instr) => instr.fmt(f)?,
                None => '?'.fmt(f)?,
            }
        }
        Ok(())
    }
}
