use std::fmt;

use crate::util::grid::Grid;
use crate::util::point_2d::Point2d;
use std::collections::HashSet;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Plot {
    Empty,
    Tree,
}

impl From<char> for Plot {
    fn from(input: char) -> Self {
        match input {
            '.' => Plot::Empty,
            '#' => Plot::Tree,
            _ => panic!("Could not parse '{input}' to an Plot"),
        }
    }
}

impl fmt::Display for Plot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let string_value = match self {
            Plot::Empty => String::from("."),
            Plot::Tree => String::from("#"),
        };

        write!(f, "{string_value}")
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Forest {
    map: Grid<Plot>,
    width: i32,
}

impl Forest {
    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn tree_locations(&self) -> HashSet<Point2d<i32>> {
        self.map
            .iter()
            .filter_map(|(point, plot)| match plot {
                Plot::Tree => Some(*point),
                Plot::Empty => None,
            })
            .collect()
    }
}

impl<const N: usize> From<&[&str; N]> for Forest {
    fn from(input: &[&str; N]) -> Self {
        Forest::from(input.as_slice())
    }
}

impl From<&[&str]> for Forest {
    fn from(input: &[&str]) -> Self {
        let input_strings: Vec<String> = input.iter().map(ToString::to_string).collect();

        Forest::from(input_strings.as_slice())
    }
}

impl From<&[String]> for Forest {
    fn from(input: &[String]) -> Self {
        let width = input.len().try_into().expect("input is too large");
        let mut map = Grid::default();

        for (row, line) in input.iter().enumerate() {
            for (col, c) in line.char_indices() {
                map.insert_with_coords(
                    i32::try_from(col).unwrap(),
                    i32::try_from(row).unwrap(),
                    &Plot::from(c),
                );
            }
        }

        Forest { map, width }
    }
}

impl fmt::Display for Forest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forest_from_str_array() {
        let expected_grid = Grid::from([
            (Point2d::new(0, 0), Plot::Empty),
            (Point2d::new(1, 0), Plot::Tree),
            (Point2d::new(2, 0), Plot::Empty),
            (Point2d::new(0, 1), Plot::Tree),
            (Point2d::new(1, 1), Plot::Tree),
            (Point2d::new(2, 1), Plot::Empty),
            (Point2d::new(0, 2), Plot::Empty),
            (Point2d::new(1, 2), Plot::Tree),
            (Point2d::new(2, 2), Plot::Empty),
        ]);

        let expected = Forest {
            map: expected_grid,
            width: 3,
        };

        let result = Forest::from(&[".#.", "##.", ".#."]);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_forest_tree_locations() {
        let forest = Forest::from(&[".#.", "##.", ".#.", "##."]);

        let expected = HashSet::from([
            Point2d::new(1, 0),
            Point2d::new(0, 1),
            Point2d::new(1, 1),
            Point2d::new(1, 2),
            Point2d::new(0, 3),
            Point2d::new(1, 3),
        ]);

        let result = forest.tree_locations();

        assert_eq!(result, expected);
    }
}
