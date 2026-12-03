#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub fn distance_to(self, other: Self) -> usize {
        let self_value = self as usize;
        let other_value = other as usize;

        if self_value == other_value {
            6
        } else {
            (other_value + 6 - self_value) % 6
        }
    }
}

impl From<char> for Waypoint {
    fn from(input: char) -> Waypoint {
        match input {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Could not parse '{input}' to a Waypoint"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_char() {
        let expected = vec![
            Waypoint::Red,
            Waypoint::Orange,
            Waypoint::Yellow,
            Waypoint::Green,
            Waypoint::Blue,
            Waypoint::Violet,
        ];

        let result: Vec<Waypoint> = "roygbv".chars().map(Waypoint::from).collect();

        assert_eq!(result, expected);
    }

    #[test]
    fn test_distance_to() {
        let start = Waypoint::Yellow;

        let waypoints = vec![
            Waypoint::Red,
            Waypoint::Orange,
            Waypoint::Yellow,
            Waypoint::Green,
            Waypoint::Blue,
            Waypoint::Violet,
        ];

        let results: Vec<usize> = waypoints
            .into_iter()
            .map(|end| start.distance_to(end))
            .collect();

        assert_eq!(results, vec![4, 5, 6, 1, 2, 3]);
    }
}
