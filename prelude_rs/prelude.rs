pub use anyhow::{Context, Result};
pub use itertools::Itertools;
pub use pathfinding::prelude::{astar, bfs, dijkstra}; // <-- Re-export common items
pub use regex::Regex;
pub use rustc_hash::{FxHashMap, FxHashSet};
pub use std::collections::HashMap;
pub use std::collections::HashSet;
pub use std::collections::VecDeque;
pub use std::sync::LazyLock;

use std::io::Read;

pub fn read_stdin() -> Result<String> {
    let mut buf = String::new();
    std::io::stdin()
        .read_to_string(&mut buf)
        .context("failed to read from stdin")?;
    Ok(buf)
}

use std::ops::{Index, IndexMut};

pub type Pos = (isize, isize);
pub type UPos = (usize, usize);

pub const DIRS4: [Pos; 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)]; // N, E, S, W
pub const DIRS8: [Pos; 8] = [
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<T>,
}

impl<T> Grid<T> {
    pub fn from_input(input: &str, mut map_fn: impl FnMut(u8) -> T) -> Self {
        let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let rows = lines.len();
        let cols = lines.first().map_or(0, |l| l.len());
        let mut data = Vec::with_capacity(rows * cols);
        for line in lines {
            data.extend(line.iter().copied().map(&mut map_fn));
        }
        Self { rows, cols, data }
    }

    pub fn in_bounds(&self, (r, c): Pos) -> bool {
        r >= 0 && c >= 0 && (r as usize) < self.rows && (c as usize) < self.cols
    }

    pub fn get(&self, pos: Pos) -> Option<&T> {
        self.in_bounds(pos)
            .then(|| &self.data[pos.0 as usize * self.cols + pos.1 as usize])
    }

    pub fn uget(&self, pos: UPos) -> Option<&T> {
        self.get((pos.0 as isize, pos.1 as isize))
    }

    pub fn get_mut(&mut self, pos: Pos) -> Option<&mut T> {
        self.in_bounds(pos)
            .then(|| &mut self.data[pos.0 as usize * self.cols + pos.1 as usize])
    }

    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.data.iter().enumerate().map(|(idx, val)| {
            let r = (idx / self.cols) as isize;
            let c = (idx % self.cols) as isize;
            ((r, c), val)
        })
    }

    pub fn neighbors4(&self, (r, c): Pos) -> impl Iterator<Item = (Pos, &T)> {
        DIRS4.into_iter().filter_map(move |(dr, dc)| {
            let next = (r + dr, c + dc);
            self.get(next).map(|v| (next, v))
        })
    }

    pub fn neighbors8(&self, (r, c): Pos) -> impl Iterator<Item = (Pos, &T)> {
        DIRS8.into_iter().filter_map(move |(dr, dc)| {
            let next = (r + dr, c + dc);
            self.get(next).map(|v| (next, v))
        })
    }
}

impl Grid<u8> {
    /// Zero-allocation byte grid (ideal for ASCII maps like '.', '#', '^')
    pub fn from_bytes(input: &str) -> Self {
        Self::from_input(input, |b| b)
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;
    fn index(&self, (r, c): Pos) -> &Self::Output {
        &self.data[r as usize * self.cols + c as usize]
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, (r, c): Pos) -> &mut Self::Output {
        &mut self.data[r as usize * self.cols + c as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_GRID: &str = "\
..@.
.@#@
....";

    #[test]
    fn test_from_bytes_and_indexing() {
        let mut grid = Grid::from_bytes(SAMPLE_GRID);
        assert_eq!(grid.rows, 3);
        assert_eq!(grid.cols, 4);
        assert_eq!(grid[(0, 2)], b'@');
        assert_eq!(grid[(1, 2)], b'#');

        grid[(1, 2)] = b'.';
        assert_eq!(grid[(1, 2)], b'.');
    }

    #[test]
    fn test_from_input_mapped_types() {
        let grid = Grid::from_input("12\n34", |b| (b - b'0') as i32);
        assert_eq!(grid.rows, 2);
        assert_eq!(grid.cols, 2);
        assert_eq!(grid[(0, 0)], 1);
        assert_eq!(grid[(1, 1)], 4);
    }

    #[test]
    fn test_bounds_and_safe_get() {
        let grid = Grid::from_bytes(SAMPLE_GRID);
        assert!(grid.in_bounds((0, 0)));
        assert!(grid.in_bounds((2, 3)));
        assert!(!grid.in_bounds((-1, 0)));
        assert!(!grid.in_bounds((0, -1)));
        assert!(!grid.in_bounds((3, 0)));
        assert!(!grid.in_bounds((0, 4)));

        assert_eq!(grid.get((-1, 0)), None);
        assert_eq!(grid.get((1, 1)), Some(&b'@'));
    }

    #[test]
    fn test_neighbors4_corner_and_center() {
        let grid = Grid::from_bytes(SAMPLE_GRID);

        // Top-left corner (0, 0) has only 2 valid orthogonal neighbors
        let corner: Vec<Pos> = grid.neighbors4((0, 0)).map(|(pos, _)| pos).collect();
        assert_eq!(corner, vec![(0, 1), (1, 0)]);

        // Interior cell (1, 1) has all 4 orthogonal neighbors (N, E, S, W)
        let center: Vec<(Pos, u8)> = grid
            .neighbors4((1, 1))
            .map(|(pos, &ch)| (pos, ch))
            .collect();
        assert_eq!(
            center,
            vec![
                ((0, 1), b'.'),
                ((1, 2), b'#'),
                ((2, 1), b'.'),
                ((1, 0), b'.'),
            ]
        );
    }

    #[test]
    fn test_neighbors8_counts() {
        let grid = Grid::from_bytes(SAMPLE_GRID);

        assert_eq!(grid.neighbors8((0, 0)).count(), 3); // Corner
        assert_eq!(grid.neighbors8((0, 1)).count(), 5); // Top edge
        assert_eq!(grid.neighbors8((1, 1)).count(), 8); // Interior
    }

    #[test]
    fn test_iter_coordinates() {
        let grid = Grid::from_bytes(SAMPLE_GRID);
        let rolls: Vec<Pos> = grid
            .iter()
            .filter_map(|(pos, &ch)| (ch == b'@').then_some(pos))
            .collect();

        assert_eq!(rolls, vec![(0, 2), (1, 1), (1, 3)]);
    }
}
