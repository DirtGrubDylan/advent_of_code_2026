use std::fmt;
use std::iter;
use std::panic;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Color {
    fn from(input: char) -> Color {
        match input {
            '?' => Color::Unknown,
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Could not parse '{input}' to a Waypoint"),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let string_value = match self {
            Color::Unknown => "?",
            Color::Red => "r",
            Color::Orange => "o",
            Color::Yellow => "y",
            Color::Green => "g",
            Color::Blue => "b",
            Color::Violet => "v",
        };

        write!(f, "{string_value}")
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Barcode {
    values: Vec<Color>,
}

#[derive(Debug, PartialEq)]
pub struct BarcodeParseError;

impl Barcode {
    pub fn get_shortest_sequence(&self) -> Vec<Color> {
        (1..=self.values.len())
            .find_map(|chunk_size| self.get_shortest_sequence_for(chunk_size))
            .unwrap_or_else(|| panic!("{self:?} is broken?"))
    }

    fn get_shortest_sequence_for(&self, chunk_size: usize) -> Option<Vec<Color>> {
        self.values
            .chunks(chunk_size)
            .try_fold(Vec::new(), |acc, chunk| {
                if acc.is_empty() {
                    Some(chunk.into())
                } else {
                    Barcode::fold_color_chunks(&acc, chunk)
                }
            })
    }

    fn fold_color_chunks(first: &[Color], second: &[Color]) -> Option<Vec<Color>> {
        first
            .iter()
            .zip(second.iter().chain(iter::repeat(&Color::Unknown)))
            .map(|(left, right)| match (left, right) {
                _ if (left == right) || (right == &Color::Unknown) => Some(*left),
                (&Color::Unknown, _) => Some(*right),
                _ => None,
            })
            .collect()
    }
}

impl FromStr for Barcode {
    type Err = BarcodeParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        panic::catch_unwind(|| input.chars().map(Color::from).collect())
            .map(|values| Barcode { values })
            .map_err(|_| BarcodeParseError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_barcode_from_str_err() {
        let input = "nope";

        let result = input.parse::<Barcode>();

        assert_eq!(result, Err(BarcodeParseError));
    }

    #[test]
    fn test_barcode_from_str_ok() {
        let input = "?rv";

        let expected = Barcode {
            values: vec![Color::Unknown, Color::Red, Color::Violet],
        };

        let result = input.parse();

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn test_get_shortest_sequence() {
        let inputs = vec![
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        ];

        let expected = vec![
            vec![Color::Red, Color::Green, Color::Blue],
            vec![Color::Violet, Color::Red],
            vec![
                Color::Orange,
                Color::Unknown,
                Color::Yellow,
                Color::Violet,
                Color::Unknown,
            ],
            vec![Color::Unknown, Color::Violet, Color::Blue, Color::Green],
            vec![Color::Blue],
            vec![Color::Unknown],
            vec![
                Color::Red,
                Color::Red,
                Color::Orange,
                Color::Violet,
                Color::Blue,
                Color::Red,
                Color::Green,
                Color::Orange,
                Color::Green,
                Color::Unknown,
                Color::Yellow,
                Color::Yellow,
                Color::Unknown,
                Color::Violet,
                Color::Red,
                Color::Orange,
            ],
        ];

        let results: Vec<Vec<Color>> = inputs
            .into_iter()
            .filter_map(|s| s.parse::<Barcode>().ok())
            .map(|barcode| barcode.get_shortest_sequence())
            .collect();

        assert_eq!(results, expected);
    }
}
