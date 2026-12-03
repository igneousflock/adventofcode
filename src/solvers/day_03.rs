use std::fmt::Display;

use crate::util::{FromChar, Grid};

use super::Solver;

#[derive(Debug)]
pub struct Day03(Grid<Square>);

impl Solver for Day03 {
    fn with_input(input: String) -> Self {
        let grid = Grid::from_input(&input);
        Self(grid)
    }

    fn part1(&self) -> Option<String> {
        let squares = self
            .trees_except_last_col_and_row()
            // get the other corners of all squares
            .flat_map(|(x, y)| self.square_coords_from(x, y))
            // count squares where arell corners are trees
            .filter(|square| {
                square
                    .iter()
                    .map(|(x, y)| self.0.get(*x, *y))
                    .all(|tile| matches!(tile, Square::Tree))
            })
            .count();

        Some(squares.to_string())
    }

    fn part2(&self) -> Option<String> {
        let squares = self
            .trees_except_last_col_and_row()
            // get the other corners of all rotated squares
            .flat_map(|(x, y)| self.rotated_square_coords_from(x, y))
            .filter(|square| {
                square
                    .iter()
                    .map(|(x, y)| self.0.get_checked(*x, *y))
                    .all(|s| matches!(s, Some(Square::Tree)))
            })
            .count();

        Some(squares.to_string())
    }
}

impl Day03 {
    fn trees_except_last_col_and_row(&self) -> impl Iterator<Item = (usize, usize)> {
        self.0
            .get_area((0, 0), (self.0.width() - 2, self.0.height() - 2))
            .filter_map(|tile| matches!(tile.value, Square::Tree).then_some((tile.x, tile.y)))
    }

    /// From a given point starting at n=2 and going up, return the coordinates of the corners of each square with a
    /// side length of n, going clockwise
    fn square_coords_from(&self, x: usize, y: usize) -> impl Iterator<Item = [(usize, usize); 3]> {
        let max_side_length = usize::min(self.0.width() - x, self.0.height() - y);
        let max_corner_distance = max_side_length - 1;
        (1..=max_corner_distance).map(move |n| [(x + n, y), (x + n, y + n), (x, y + n)])
    }

    fn rotated_square_coords_from(
        &self,
        x: usize,
        y: usize,
    ) -> impl Iterator<Item = [(usize, usize); 3]> {
        let h = self.0.height();

        let max_n = h - y;
        (1..max_n).flat_map(move |n| self.rotated_square_coords_from_len(x, y, n))
    }

    fn rotated_square_coords_from_len(
        &self,
        x: usize,
        y: usize,
        n: usize,
    ) -> impl Iterator<Item = [(usize, usize); 3]> {
        // number of rotations is bounded by:
        // - lower:
        //      - 0 (minimal)
        //      - n - (w - (x + 1)) = n + x + 1 - w
        // - upper:
        //      - side length - 1 (maximal)
        //      - x (space to left of top-left corner)
        let min_rotations = (n + x + 1).saturating_sub(self.0.width());
        let max_rotations = usize::min(n - 1, x);

        (min_rotations..=max_rotations).map(move |r| rotate_n(x, y, n, r))
    }
}

fn rotate_n(x: usize, y: usize, n: usize, r: usize) -> [(usize, usize); 3] {
    [
        (x + n - r, y + r),
        (x + n - 2 * r, y + n),
        (x - r, y + n - r),
    ]
}

#[derive(Clone, Copy, Debug)]
pub enum Square {
    Empty,
    Tree,
}

impl FromChar for Square {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Self::Empty,
            '#' => Self::Tree,
            _ => panic!("invalid character: `{c}`"),
        }
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => '.',
            Self::Tree => 'X',
        }
        .fmt(f)
    }
}
