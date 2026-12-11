use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    ReplaceAll(usize, usize),
    ToOctal,
    Backspace,
}

#[derive(Debug, PartialEq)]
struct ButtonParseError;

impl Button {
    fn apply_to(&self, display: usize) -> usize {
        match self {
            Button::Append(value) => display * 10 + value,
            Button::Multiply(value) => display * value,
            Button::Divide(value) => display / value,
            Button::ReplaceAll(replace, with) => display
                .to_string()
                .replace(replace.to_string().as_str(), with.to_string().as_str())
                .parse()
                .unwrap(),
            Button::ToOctal => format!("{display:o}").parse().unwrap(),
            Button::Backspace => display / 10,
        }
    }
}

impl FromStr for Button {
    type Err = ButtonParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let numbers: Vec<usize> = input
            .matches(char::is_numeric)
            .filter_map(|s| s.parse().ok())
            .collect();

        match numbers.as_slice() {
            [value] if input.contains('*') => Ok(Button::Multiply(*value)),
            [value] if input.contains('/') => Ok(Button::Divide(*value)),
            [value] => Ok(Button::Append(*value)),
            [replace, with] => Ok(Button::ReplaceAll(*replace, *with)),
            [] if input == "[oct]" => Ok(Button::ToOctal),
            [] if input == "[bksp]" => Ok(Button::Backspace),
            _ => Err(ButtonParseError),
        }
    }
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Button::Append(value) => write!(f, "[{value}]"),
            Button::Multiply(value) => write!(f, "[*{value}]"),
            Button::Divide(value) => write!(f, "[/{value}]"),
            Button::ReplaceAll(replace, with) => write!(f, "[{replace}->{with}]"),
            Button::ToOctal => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Microwave {
    display: usize,
    buttons: Vec<Button>,
}

#[derive(Debug, PartialEq)]
pub struct MicrowaveParseError;

impl Microwave {
    pub fn all_possible_displays(&self, button_limit: Option<usize>) -> HashSet<usize> {
        let mut displays = HashSet::from([0]);

        for _ in 0..button_limit.unwrap_or(usize::MAX) {
            let mut was_modified = false;

            for display in displays.clone() {
                for button in &self.buttons {
                    let new_display = button.apply_to(display);

                    if new_display <= 9_999 {
                        was_modified |= displays.insert(new_display);
                    }
                }
            }

            if !was_modified {
                break;
            }
        }

        displays
    }
}

impl FromStr for Microwave {
    type Err = MicrowaveParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input
            .split(' ')
            .map(str::parse)
            .collect::<Result<Vec<Button>, _>>()
            .map(|buttons| Microwave {
                display: 0,
                buttons,
            })
            .map_err(|_| MicrowaveParseError)
    }
}

impl fmt::Display for Microwave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.display)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button_apply_to_zero() {
        let buttons = vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::ReplaceAll(1, 9),
            Button::ReplaceAll(0, 9),
            Button::ToOctal,
            Button::Backspace,
        ];

        let expected = vec![9, 0, 0, 0, 9, 0, 0];

        let result: Vec<usize> = buttons
            .into_iter()
            .map(|button| button.apply_to(0))
            .collect();

        assert_eq!(result, expected);
    }

    #[test]
    fn test_button_apply_to_eleven() {
        let buttons = vec![
            Button::Append(8),
            Button::Multiply(9),
            Button::Divide(4),
            Button::ReplaceAll(1, 9),
            Button::ReplaceAll(0, 9),
            Button::ToOctal,
            Button::Backspace,
        ];

        let expected = vec![118, 99, 2, 99, 11, 13, 1];

        let result: Vec<usize> = buttons
            .into_iter()
            .map(|button| button.apply_to(11))
            .collect();

        assert_eq!(result, expected);
    }

    #[test]
    fn test_microwave_fromstr_err() {
        let result = "nope".parse::<Microwave>();

        assert_eq!(result, Err(MicrowaveParseError));
    }

    #[test]
    fn test_microwave_fromstr_ok() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let expected = Microwave {
            display: 0,
            buttons: vec![
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::ReplaceAll(1, 9),
                Button::ToOctal,
                Button::Backspace,
            ],
        };

        let result = input.parse();

        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn test_microwave_all_possible_displays_with_three_buttons() {
        let microwave: Microwave = "[9] [*9] [/2] [1->9] [oct] [bksp]".parse().unwrap();

        let expected = HashSet::from([
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
        ]);

        let result = microwave.all_possible_displays(Some(3));

        assert_eq!(result, expected);
    }
}
