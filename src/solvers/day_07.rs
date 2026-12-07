use std::{collections::HashMap, fmt::Display, ops::Add};

use arrayvec::ArrayVec;
use itertools::Itertools;

use super::Solver;

#[derive(Debug)]
pub struct Day07(Vec<Directions>);

impl Solver for Day07 {
    fn with_input(input: String) -> Self {
        let directions = input.lines().map(Directions::parse_line).collect_vec();

        Self(directions)
    }

    fn part1(&self) -> Option<String> {
        let graph: HashMap<NodeId, Position> = self
            .0
            .iter()
            .map(|d| match d {
                Directions::At { node, coords } => (node.clone(), Position::Concrete(*coords)),
                Directions::Relative { node, dist, from } => {
                    (node.clone(), Position::Relative(*dist, from.clone()))
                }
                Directions::Between { node, a, b } => {
                    (node.clone(), Position::Between(a.clone(), b.clone()))
                }
            })
            .collect();

        let shovel = find_position(&NodeId::from_str("SHOVEL"), &graph).to_string();

        Some(shovel)
    }
}

fn find_position(node: &NodeId, graph: &HashMap<NodeId, Position>) -> Coords {
    match graph.get(node).unwrap() {
        Position::Concrete(coords) => *coords,
        Position::Relative(distance, from) => {
            let from = find_position(from, graph);
            from + *distance
        }
        Position::Between(a, b) => {
            let a = find_position(a, graph);
            let b = find_position(b, graph);
            a.halfway_to(b)
        }
    }
}

enum Position {
    Concrete(Coords),
    Relative(Distance, NodeId),
    Between(NodeId, NodeId),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct NodeId(ArrayVec<u8, 6>);

impl NodeId {
    fn from_str(s: &str) -> Self {
        Self(s.bytes().collect())
    }
}

#[derive(Clone, Copy, Debug)]
struct Coords(i32, i32);

impl Coords {
    fn halfway_to(self, b: Self) -> Self {
        let x = (self.0 + b.0) / 2;
        let y = (self.1 + b.1) / 2;
        Self(x, y)
    }
}

#[derive(Clone, Copy, Debug)]
struct Distance(i32, i32);

impl Add<Distance> for Coords {
    type Output = Self;

    fn add(self, Distance(dx, dy): Distance) -> Self::Output {
        let Self(x, y) = self;
        Self(x + dx, y + dy)
    }
}

#[derive(Clone, Debug)]
enum Directions {
    At {
        node: NodeId,
        coords: Coords,
    },
    Relative {
        node: NodeId,
        dist: Distance,
        from: NodeId,
    },
    Between {
        node: NodeId,
        a: NodeId,
        b: NodeId,
    },
}

impl Directions {
    fn parse_line(line: &str) -> Self {
        let mut tokens = TokenStream::new(
            line.split_whitespace()
                .map(|word| Token::from_word(word.as_bytes())),
        );

        let node = tokens.expect_name();

        tokens.expect_is();

        match tokens.next().unwrap() {
            Token::At => {
                let coords = tokens.expect_coords();

                Self::At { node, coords }
            }
            Token::Between => {
                let a = tokens.expect_name();
                tokens.expect_and();
                let b = tokens.expect_name();

                Self::Between { node, a, b }
            }
            Token::Dist(dx, dy) => {
                let dist = Distance(dx, dy);
                tokens.expect_from();
                let from = tokens.expect_name();

                Self::Relative { node, dist, from }
            }
            other => panic!("unexpected token `{other:?}`"),
        }
    }
}

struct TokenStream<I: Iterator<Item = Token>>(I);

impl<I: Iterator<Item = Token>> TokenStream<I> {
    fn new(iter: I) -> Self {
        Self(iter)
    }

    fn expect_name(&mut self) -> NodeId {
        let Token::Name(node) = self.0.next().unwrap() else {
            panic!("expected name");
        };
        NodeId(node)
    }

    fn expect_coords(&mut self) -> Coords {
        let Token::Coords(x, y) = self.0.next().unwrap() else {
            panic!("expected coords");
        };
        Coords(x, y)
    }

    fn expect_is(&mut self) {
        let Token::Is = self.0.next().unwrap() else {
            panic!("expected `is`")
        };
    }

    fn expect_and(&mut self) {
        let Token::And = self.0.next().unwrap() else {
            panic!("expected `and`");
        };
    }

    fn expect_from(&mut self) {
        let Token::From = self.0.next().unwrap() else {
            panic!("expected `from`");
        };
    }
}

impl<I: Iterator<Item = Token>> Iterator for TokenStream<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Name(ArrayVec<u8, 6>),
    Is,
    At,
    Between,
    And,
    From,
    Coords(i32, i32),
    Dist(i32, i32),
}

impl Token {
    fn from_word(word: &[u8]) -> Self {
        match word[0] {
            n if n.is_ascii_uppercase() => Self::Name(ArrayVec::try_from(word).unwrap()),
            b'i' => Self::Is,
            b'a' => match word[1] {
                b't' => Self::At,
                b'n' => Self::And,
                _ => panic!("invalid token: {}", str::from_utf8(word).unwrap()),
            },
            b'b' => Self::Between,
            d if d.is_ascii_digit() => {
                let (x, y) = Self::parse_comma_separated_numbers(word);
                Self::Coords(x, y)
            }
            b'-' | b'+' => {
                let (x, y) = Self::parse_comma_separated_numbers(word);
                Self::Dist(x, y)
            }
            b'f' => Self::From,
            _ => panic!("invalid token: {}", str::from_utf8(word).unwrap()),
        }
    }

    fn parse_comma_separated_numbers(word: &[u8]) -> (i32, i32) {
        let (x, y) = word.split(|c| *c == b',').collect_tuple().unwrap();
        let x = str::from_utf8(x).unwrap().parse().unwrap();
        let y = str::from_utf8(y).unwrap().parse().unwrap();
        (x, y)
    }
}

impl Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        str::from_utf8(&self.0).unwrap().fmt(f)
    }
}

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl Display for Distance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:+},{:+}", self.0, self.1)
    }
}

impl Display for Directions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Directions::At { node, coords } => {
                write!(f, "{node} is at {coords}")
            }
            Directions::Relative {
                node,
                dist: distance,
                from,
            } => {
                write!(f, "{node} is {distance} from {from}")
            }
            Directions::Between { node, a, b } => {
                write!(f, "{node} is between {a} and {b}")
            }
        }
    }
}
