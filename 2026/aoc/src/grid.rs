use std::collections::BTreeMap;
use std::convert::Infallible;
use std::fmt::Display;
use std::ops::{Index, Range};
use std::str::FromStr;

/// Grid coordinate `[x, y]`
pub type Pos = [isize; 2];

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug, Clone, Copy)]
struct Key {
    // field-order gives row-major iteration
    y: isize,
    x: isize,
}

#[derive(Default, Debug, Clone)]
pub struct Grid<T> {
    data: BTreeMap<Key, T>,
    left: isize,
    right: isize,
    top: isize,
    bottom: isize,
}

impl<T> Grid<T> {
    pub fn x_range(&self) -> Range<isize> {
        self.left..self.right
    }

    pub fn y_range(&self) -> Range<isize> {
        self.top..self.bottom
    }

    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.data
            .iter()
            .map(|(&Key { y, x }, value)| ([x, y], value))
    }

    pub fn iter_from(&self, [x, y]: Pos) -> impl Iterator<Item = (Pos, &T)> {
        self.data
            .range(Key { y, x }..)
            .map(|(&Key { y, x }, value)| ([x, y], value))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Pos, &mut T)> {
        self.data
            .iter_mut()
            .map(|(&Key { y, x }, value)| ([x, y], value))
    }

    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        let x_range = self.x_range();

        self.y_range()
            .flat_map(move |y| x_range.clone().map(move |x| [x, y]))
    }

    pub fn get(&self, [x, y]: Pos) -> Option<&T> {
        self.data.get(&Key { y, x })
    }

    pub fn contains(&self, [x, y]: Pos) -> bool {
        self.data.contains_key(&Key { y, x })
    }

    pub fn insert(&mut self, [x, y]: Pos, value: T) -> Option<T> {
        let key = Key { y, x };
        self.extend_bounds(key);
        self.data.insert(key, value)
    }

    pub fn get_mut(&mut self, [x, y]: Pos) -> Option<&mut T> {
        self.data.get_mut(&Key { y, x })
    }

    pub fn entry(&mut self, [x, y]: Pos) -> &mut T
    where
        T: Default,
    {
        let key = Key { y, x };
        self.extend_bounds(key);
        self.data.entry(key).or_default()
    }

    fn extend_bounds(&mut self, Key { x, y }: Key) {
        if self.data.is_empty() {
            (self.left, self.right, self.top, self.bottom) = (x, x + 1, y, y + 1);
        } else {
            self.left = self.left.min(x);
            self.right = self.right.max(x + 1);
            self.top = self.top.min(y);
            self.bottom = self.bottom.max(y + 1);
        }
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;

    fn index(&self, [x, y]: Pos) -> &Self::Output {
        &self.data[&Key { y, x }]
    }
}

impl FromStr for Grid<char> {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut grid = Grid::default();

        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.trim_end().chars().enumerate() {
                grid.insert([x as isize, y as isize], c);
            }
        }

        Ok(grid)
    }
}

impl Display for Grid<char> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in self.y_range() {
            for x in self.x_range() {
                write!(f, "{}", self.get([x, y]).unwrap_or(&' '))?
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl Display for Grid<()> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in self.y_range() {
            for x in self.x_range() {
                write!(f, "{}", if self.contains([x, y]) { '#' } else { ' ' })?
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        let grid: Grid<char> = Grid::default();

        assert!(grid.x_range().is_empty());
        assert!(grid.y_range().is_empty());
        assert_eq!(grid.iter().count(), 0);
        assert_eq!(grid.positions().count(), 0);
        assert_eq!(grid.to_string(), "");
    }

    #[test]
    fn test_single_cell_away_from_origin() {
        let mut grid = Grid::default();
        grid.insert([10, 20], 'a');

        assert_eq!(grid.x_range(), 10..11);
        assert_eq!(grid.y_range(), 20..21);
        assert_eq!(grid.positions().collect::<Vec<_>>(), vec![[10, 20]]);
        assert_eq!(grid.iter().collect::<Vec<_>>(), vec![([10, 20], &'a')]);
    }

    #[test]
    fn test_negative_bounds() {
        let mut grid = Grid::default();
        grid.insert([-2, -3], 'a');
        grid.insert([1, 4], 'b');

        assert_eq!(grid.x_range(), -2..2);
        assert_eq!(grid.y_range(), -3..5);

        let positions: Vec<_> = grid.positions().collect();
        assert_eq!(positions.len(), 4 * 8);
        assert_eq!(positions.first(), Some(&[-2, -3]));
        assert_eq!(positions.last(), Some(&[1, 4]));
    }

    #[test]
    fn test_positions_row_major() {
        let mut grid = Grid::default();
        grid.insert([0, 0], 'a');
        grid.insert([1, 1], 'b');

        let positions: Vec<_> = grid.positions().collect();

        assert_eq!(positions, vec![[0, 0], [1, 0], [0, 1], [1, 1]]);
    }

    #[test]
    fn test_iter_row_major() {
        let mut grid = Grid::default();
        // Inserted in column-major order to check iteration isn't insertion order
        grid.insert([0, 0], 'a');
        grid.insert([0, 1], 'c');
        grid.insert([1, 0], 'b');
        grid.insert([1, 1], 'd');

        let values: Vec<_> = grid.iter().map(|(_, &c)| c).collect();
        let positions: Vec<_> = grid.iter().map(|(pos, _)| pos).collect();

        assert_eq!(values, vec!['a', 'b', 'c', 'd']);
        assert_eq!(positions, vec![[0, 0], [1, 0], [0, 1], [1, 1]]);
    }

    #[test]
    fn test_iter_from_row_major() {
        let mut grid = Grid::default();
        grid.insert([0, 0], 'a');
        grid.insert([0, 1], 'c');
        grid.insert([1, 0], 'b');
        grid.insert([1, 1], 'd');

        let positions: Vec<_> = grid.iter_from([1, 0]).map(|(pos, _)| pos).collect();

        assert_eq!(positions, vec![[1, 0], [0, 1], [1, 1]]);
    }

    #[test]
    fn test_iter_from_missing_start() {
        let mut grid = Grid::default();
        grid.insert([0, 0], 'a');
        grid.insert([5, 0], 'b');
        grid.insert([0, 1], 'c');

        let values: Vec<_> = grid.iter_from([1, 0]).map(|(_, &c)| c).collect();
        assert_eq!(values, vec!['b', 'c']);

        assert_eq!(grid.iter_from([1, 1]).count(), 0);
    }

    #[test]
    fn test_contains() {
        let mut grid = Grid::default();
        grid.insert([3, 5], 'a');

        assert!(grid.contains([3, 5]));
        assert!(!grid.contains([5, 3]));
        assert!(!grid.contains([0, 0]));
    }

    #[test]
    fn test_get_and_index() {
        let mut grid = Grid::default();
        grid.insert([3, 5], 'a');

        assert_eq!(grid.get([3, 5]), Some(&'a'));
        assert_eq!(grid[[3, 5]], 'a');

        // Transposed position must not match
        assert_eq!(grid.get([5, 3]), None);
    }

    #[test]
    #[should_panic]
    fn test_index_missing_panics() {
        let grid: Grid<char> = Grid::default();

        let _ = grid[[0, 0]];
    }

    #[test]
    fn test_insert_returns_previous() {
        let mut grid = Grid::default();

        assert_eq!(grid.insert([0, 0], 'a'), None);
        assert_eq!(grid.insert([0, 0], 'b'), Some('a'));
        assert_eq!(grid[[0, 0]], 'b');
    }

    #[test]
    fn test_get_mut_does_not_insert() {
        let mut grid = Grid::default();
        grid.insert([0, 0], 'a');

        assert_eq!(grid.get_mut([5, 5]), None);
        assert_eq!(grid.iter().count(), 1);
        assert_eq!(grid.x_range(), 0..1);
        assert_eq!(grid.y_range(), 0..1);

        *grid.get_mut([0, 0]).unwrap() = 'b';
        assert_eq!(grid[[0, 0]], 'b');
    }

    #[test]
    fn test_entry_inserts_default_and_extends_bounds() {
        let mut grid: Grid<u32> = Grid::default();

        *grid.entry([2, 3]) += 1;
        *grid.entry([2, 3]) += 1;
        *grid.entry([-1, 0]) += 1;

        assert_eq!(grid[[2, 3]], 2);
        assert_eq!(grid[[-1, 0]], 1);
        assert_eq!(grid.x_range(), -1..3);
        assert_eq!(grid.y_range(), 0..4);
    }

    #[test]
    fn test_iter_mut() {
        let mut grid = Grid::default();
        grid.insert([0, 0], 1);
        grid.insert([1, 2], 2);

        for (pos, value) in grid.iter_mut() {
            *value += 10 * pos[0] + 100 * pos[1];
        }

        assert_eq!(grid[[0, 0]], 1);
        assert_eq!(grid[[1, 2]], 212);
    }

    #[test]
    fn test_insert_while_iterating_positions() {
        let mut grid = Grid::default();
        grid.insert([0, 0], '#');
        grid.insert([1, 1], '#');

        for pos in grid.positions() {
            grid.entry(pos);
        }

        assert_eq!(grid.iter().count(), 4);
    }

    #[test]
    fn test_display() {
        let mut grid = Grid::default();
        grid.insert([-1, 0], '#');
        grid.insert([1, 1], '@');

        assert_eq!(grid.to_string(), "#  \n  @\n");
    }
}
