use std::{collections::HashSet, fmt::Display};

use super::Solver;

#[derive(Debug)]
pub struct Day05(Vec<Button>);

impl Solver for Day05 {
    fn with_input(input: String) -> Self {
        Self(
            input
                .split_whitespace()
                .map(|instr| Button::parse(instr.as_bytes()))
                .collect(),
        )
    }

    fn part1(&self) -> Option<String> {
        // naive solution - walk the tree of permutations and record each number seen
        let mut seen = HashSet::from([0]);

        for button in &self.0 {
            let num = Screen(0).press(*button);
            seen.insert(num.0);

            for button2 in &self.0 {
                let num = num.press(*button2);
                seen.insert(num.0);

                for button3 in &self.0 {
                    let num = num.press(*button3);
                    seen.insert(num.0);
                }
            }
        }

        Some(seen.iter().sum::<u32>().to_string())
    }

    fn part2(&self) -> Option<String> {
        let mut seen = HashSet::from([0]);

        populate_presses_from_screen(Screen(0), &self.0, &mut seen, None);

        Some(seen.iter().sum::<u32>().to_string())
    }
}

fn populate_presses_from_screen(
    screen: Screen,
    buttons: &[Button],
    seen: &mut HashSet<u32>,
    max_depth: Option<usize>,
) {
    for button in buttons {
        let next_screen = screen.press_limited(*button);
        if seen.insert(next_screen.0) && max_depth != Some(0) {
            populate_presses_from_screen(next_screen, buttons, seen, max_depth.map(|n| n - 1));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Screen(u32);

impl Screen {
    fn press_limited(self, button: Button) -> Self {
        let new = self.press(button);
        if new.0 > 9999 { self } else { new }
    }

    fn press(self, button: Button) -> Self {
        match button {
            Button::Append(digit) => Self(self.0 * 10 + digit),
            Button::Mult(factor) => Self(self.0 * factor),
            Button::Div(divisor) => Self(self.0 / divisor),
            Button::Replace { target, with } => {
                // TODO: too many allocations

                let mut buffer = itoa::Buffer::new();
                let s = buffer.format(self.0);

                let new = s
                    .replace(char::from_digit(target, 10).unwrap(), &format!("{with}"))
                    .parse()
                    .unwrap();

                Self(new)
            }
            Button::Oct => Self(format!("{:o}", self.0).parse().unwrap()),
            Button::Bksp => Self(self.0 / 10),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace { target: u32, with: u32 },
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &[u8]) -> Self {
        debug_assert_eq!(input[0], b'[');
        debug_assert_eq!(*input.last().unwrap(), b']');

        match input[1] as char {
            digit if digit.is_numeric() => {
                if input.len() == 3 {
                    Self::Append(digit.to_digit(10).expect("invalid digit"))
                } else if input.len() == 6 {
                    debug_assert_eq!(&input[2..4], b"->");

                    let with = (input[4] as char).to_digit(10).expect("invalid digit");
                    Self::Replace {
                        target: digit.to_digit(10).expect("invalid digit"),
                        with,
                    }
                } else {
                    panic!("malformed instruction");
                }
            }
            '*' => Self::Mult((input[2] as char).to_digit(10).expect("invalid digit")),
            '/' => Self::Div((input[2] as char).to_digit(10).expect("invalid digit")),
            'o' => {
                debug_assert_eq!(input, b"[oct]");
                Self::Oct
            }
            'b' => {
                debug_assert_eq!(input, b"[bksp]");
                Self::Bksp
            }
            _ => panic!(),
        }
    }
}

impl Display for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(digit) => format!("[{digit}]"),
            Button::Mult(factor) => format!("[*{factor}]"),
            Button::Div(divisor) => format!("[/{divisor}]"),
            Button::Replace { target, with } => format!("[{target}->{with}]"),
            Button::Oct => "[oct]".to_string(),
            Button::Bksp => "[bksp]".to_string(),
        }
        .fmt(f)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn append() {
        assert_eq!(Screen(0).press(Button::Append(0)), Screen(0));
        assert_eq!(Screen(0).press(Button::Append(3)), Screen(3));
        assert_eq!(Screen(3).press(Button::Append(3)), Screen(33));
    }

    #[test]
    fn mult() {
        assert_eq!(Screen(0).press(Button::Mult(11)), Screen(0));
        assert_eq!(Screen(123).press(Button::Mult(11)), Screen(1353));
    }

    #[test]
    fn div() {
        assert_eq!(Screen(0).press(Button::Div(7)), Screen(0));
        assert_eq!(Screen(118).press(Button::Div(7)), Screen(16));
        assert_eq!(Screen(16).press(Button::Div(7)), Screen(2));
    }

    #[test]
    fn replace() {
        assert_eq!(
            Screen(101).press(Button::Replace { target: 1, with: 8 }),
            Screen(808)
        );
        assert_eq!(
            Screen(0).press(Button::Replace { target: 0, with: 8 }),
            Screen(8)
        );
    }

    #[test]
    fn oct() {
        assert_eq!(Screen(123).press(Button::Oct), Screen(173));
        assert_eq!(Screen(173).press(Button::Oct), Screen(255));
    }

    #[test]
    fn bksp() {
        assert_eq!(Screen(26).press(Button::Bksp), Screen(2));
        assert_eq!(Screen(2).press(Button::Bksp), Screen(0));
    }
}
