use std::fmt::Display;

use itertools::Itertools;

#[derive(Clone, Debug)]
pub struct Grid<T> {
    w: usize,
    h: usize,
    squares: Vec<T>,
}

#[derive(Clone, Copy, Debug)]
pub struct Tile<T> {
    pub x: usize,
    pub y: usize,
    pub value: T,
}

impl<T> Grid<T> {
    pub fn from_input(input: &str) -> Self
    where
        T: FromChar,
    {
        let w = input.find('\n').expect("expected a newline");

        let squares = input
            .lines()
            .flat_map(|l| l.chars())
            .map(T::from_char)
            .collect_vec();

        let h = squares.len() / w;

        Self { w, h, squares }
    }

    pub fn width(&self) -> usize {
        self.w
    }

    pub fn height(&self) -> usize {
        self.h
    }

    pub fn get(&self, x: usize, y: usize) -> &T {
        &self.squares[self.coords_to_i(x, y)]
    }

    pub fn get_checked(&self, x: usize, y: usize) -> Option<&T> {
        if x < self.w && y < self.h {
            let i = x + y * self.h;
            Some(&self.squares[i])
        } else {
            None
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = impl Iterator<Item = Tile<&T>>> {
        self.squares.chunks(self.w).enumerate().map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, value)| Tile { x, y, value })
        })
    }

    pub fn get_area(
        &self,
        from: (usize, usize),
        to: (usize, usize),
    ) -> impl Iterator<Item = Tile<&T>> {
        debug_assert!(from.0 < self.w);
        debug_assert!(from.1 < self.h);
        debug_assert!(from.0 <= to.0 && to.0 < self.w);
        debug_assert!(from.1 <= to.1 && to.1 < self.h);

        (from.1..to.1).flat_map(move |y| {
            (from.0..to.0).map(move |x| Tile {
                x,
                y,
                value: self.get(x, y),
            })
        })
    }

    fn coords_to_i(&self, x: usize, y: usize) -> usize {
        debug_assert!(x < self.w);
        debug_assert!(y < self.h);
        x + y * self.h
    }
}

pub trait FromChar {
    fn from_char(c: char) -> Self;
}

impl<T> Display for Grid<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows() {
            for tile in row {
                tile.value.fmt(f)?;
            }
            '\n'.fmt(f)?;
        }

        Ok(())
    }
}
