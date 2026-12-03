use std::fmt;

use crate::util::grid::Grid;
use crate::util::point_2d::Point2d;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Item {
    Empty,
    Tree,
}

impl From<char> for Item {
    fn from(input: char) -> Self {
        match input {
            '.' => Item::Empty,
            '#' => Item::Tree,
            _ => panic!("Could not parse '{input}' to an Item"),
        }
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let string_value = match self {
            Item::Empty => String::from("."),
            Item::Tree => String::from("#"),
        };

        write!(f, "{string_value}")
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Forest {
    map: Grid<Item>,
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
        let mut map = Grid::default();

        for (row, line) in input.iter().enumerate() {
            for (col, c) in line.char_indices() {
                map.insert_with_coords(
                    i32::try_from(col).unwrap(),
                    i32::try_from(row).unwrap(),
                    &Item::from(c),
                );
            }
        }

        Forest { map }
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
            (Point2d::new(0, 0), Item::Empty),
            (Point2d::new(1, 0), Item::Tree),
            (Point2d::new(2, 0), Item::Empty),
            (Point2d::new(0, 1), Item::Tree),
            (Point2d::new(1, 1), Item::Tree),
            (Point2d::new(2, 1), Item::Empty),
            (Point2d::new(0, 2), Item::Empty),
            (Point2d::new(1, 2), Item::Tree),
            (Point2d::new(2, 2), Item::Empty),
            (Point2d::new(0, 3), Item::Tree),
            (Point2d::new(1, 3), Item::Tree),
            (Point2d::new(2, 3), Item::Empty),
        ]);

        let expected = Forest { map: expected_grid };

        let result = Forest::from(&[".#.", "##.", ".#.", "##."]);

        assert_eq!(result, expected);
    }
}
