use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::str::FromStr;

use crate::util::point_2d::Point2d;

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum Instruction {
    At {
        id: String,
        location: Point2d<isize>,
    },
    OffsetFrom {
        id: String,
        offset: Point2d<isize>,
        from_id: String,
    },
    Between {
        id: String,
        start_id: String,
        end_id: String,
    },
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct InstructionParseError;

impl Instruction {
    fn id(&self) -> String {
        match self {
            Instruction::At { id, location: _ }
            | Instruction::OffsetFrom {
                id,
                offset: _,
                from_id: _,
            }
            | Instruction::Between {
                id,
                start_id: _,
                end_id: _,
            } => id.clone(),
        }
    }

    fn contains_id(&self, other_id: &str) -> bool {
        match self {
            Instruction::At { id, location: _ } => id == other_id,
            Instruction::OffsetFrom {
                id,
                offset: _,
                from_id,
            } => (id == other_id) || (from_id == other_id),
            Instruction::Between {
                id,
                start_id,
                end_id,
            } => (id == other_id) || (start_id == other_id) || (end_id == other_id),
        }
    }

    fn split_line(instruction_line: &str) -> Vec<String> {
        let formatted_line = instruction_line
            .replace(" is ", ":")
            .replace("at ", "")
            .replace("between ", "")
            .replace(" from ", ":")
            .replace(" and ", ":");

        formatted_line.split(':').map(str::to_string).collect()
    }

    fn to_tuple(tuple_str: &str) -> Result<Point2d<isize>, InstructionParseError> {
        let mut tuple_split = tuple_str.split(',').filter_map(|s| s.parse().ok());

        match (tuple_split.next(), tuple_split.next()) {
            (Some(x), Some(y)) => Ok(Point2d::new(x, y)),
            _ => Err(InstructionParseError),
        }
    }
}

impl FromStr for Instruction {
    type Err = InstructionParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match Instruction::split_line(input).as_slice() {
            [id, tuple_str] if tuple_str.contains(',') => Ok(Instruction::At {
                id: id.clone(),
                location: Instruction::to_tuple(tuple_str)?,
            }),
            [id, tuple_str, from_id] if tuple_str.contains(',') => Ok(Instruction::OffsetFrom {
                id: id.clone(),
                offset: Instruction::to_tuple(tuple_str)?,
                from_id: from_id.clone(),
            }),
            [id, start_id, end_id] => Ok(Instruction::Between {
                id: id.clone(),
                start_id: start_id.clone(),
                end_id: end_id.clone(),
            }),
            _ => Err(InstructionParseError),
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::At { id, location } => {
                write!(f, "[{id} is at {},{}]", location.x, location.y)
            }
            Instruction::OffsetFrom {
                id,
                offset,
                from_id,
            } => {
                if offset.x > 0 && offset.y > 0 {
                    write!(f, "[{id} is +{},+{} from {from_id}]", offset.x, offset.y)
                } else if offset.x > 0 {
                    write!(f, "[{id} is +{},{} from {from_id}]", offset.x, offset.y)
                } else if offset.y > 0 {
                    write!(f, "[{id} is {},+{} from {from_id}]", offset.x, offset.y)
                } else {
                    write!(f, "[{id} is {},{} from {from_id}]", offset.x, offset.y)
                }
            }
            Instruction::Between {
                id,
                start_id,
                end_id,
            } => {
                write!(f, "[{id} is between {start_id} and {end_id}]")
            }
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Map {
    instructions: Vec<Instruction>,
}

impl Map {
    pub fn solve(&self, target: &str) -> Point2d<isize> {
        let ids: HashSet<String> = self.instructions.iter().map(Instruction::id).collect();
        let mut map: HashMap<String, Point2d<isize>> = HashMap::new();

        let mut queue = VecDeque::from(self.instructions.clone());
        let mut iterations = 0;

        while let Some(instruction) = queue.pop_front() {
            iterations += 1;

            match instruction.clone() {
                Instruction::At { id, location } => {
                    map.insert(id, location);
                }

                Instruction::OffsetFrom {
                    id,
                    offset,
                    from_id,
                } if map.contains_key(&from_id) => {
                    let from_id_location = map.get(&from_id).unwrap();

                    map.insert(id, *from_id_location + offset);
                }
                Instruction::OffsetFrom {
                    id,
                    offset,
                    from_id,
                } if map.contains_key(&id) => {
                    let id_location = map.get(&id).unwrap();

                    map.insert(from_id, *id_location - offset);
                }
                Instruction::Between {
                    id,
                    start_id,
                    end_id,
                } if map.contains_key(&start_id) && map.contains_key(&end_id) => {
                    let start_id_location = map.get(&start_id).unwrap();
                    let end_id_location = map.get(&end_id).unwrap();

                    map.insert(id, (*start_id_location + *end_id_location) / 2);
                }
                Instruction::Between {
                    id,
                    start_id,
                    end_id,
                } if map.contains_key(&id) && map.contains_key(&start_id) => {
                    let start_id_location = map.get(&start_id).unwrap();
                    let id_location = map.get(&id).unwrap();

                    map.insert(end_id, *id_location * 2 - *start_id_location);
                }
                Instruction::Between {
                    id,
                    start_id,
                    end_id,
                } if map.contains_key(&id) && map.contains_key(&end_id) => {
                    let id_location = map.get(&id).unwrap();
                    let end_id_location = map.get(&end_id).unwrap();

                    map.insert(start_id, *id_location * 2 - *end_id_location);
                }
                _ => {
                    queue.push_back(instruction);
                }
            }

            if iterations == 10_000 {
                for instruction in &queue {
                    for (id, point) in &map {
                        if instruction.contains_id(id) {
                            println!("{instruction} -> ({id} -> ({}, {}))", point.x, point.y);
                        }
                    }
                }

                break;
            }

            if map.contains_key(target) {
                break;
            }
        }

        *map.get(target).unwrap()
    }
}

impl<const N: usize> From<&[&str; N]> for Map {
    fn from(input: &[&str; N]) -> Self {
        Map::from(input.as_slice())
    }
}

impl From<&[&str]> for Map {
    fn from(input: &[&str]) -> Self {
        let input_strings: Vec<String> = input.iter().map(ToString::to_string).collect();

        Map::from(input_strings.as_slice())
    }
}

impl From<&[String]> for Map {
    fn from(input: &[String]) -> Self {
        Map {
            instructions: input.iter().filter_map(|line| line.parse().ok()).collect(),
        }
    }
}

impl fmt::Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let instructions_str: Vec<String> = self
            .instructions
            .iter()
            .map(|instruction| format!("{instruction}"))
            .collect();

        write!(f, "{instructions_str:#?}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instruction_parse_err() {
        let result = "nope".parse::<Instruction>();

        assert_eq!(result, Err(InstructionParseError));
    }

    #[test]
    fn test_instruction_parse_ok() {
        let inputs = [
            String::from("A is at 10606,13707"),
            String::from("B is +17,-161 from A"),
            String::from("C is -91,+60 from D"),
            String::from("E is at 10379,13888"),
            String::from("G is +0,-0 from H"),
            String::from("SHOVEL is between F and C"),
            String::from("F is at 9960,13817"),
            String::from("D is between E and B"),
        ];

        let expected = vec![
            Instruction::At {
                id: String::from("A"),
                location: Point2d::new(10_606, 13_707),
            },
            Instruction::OffsetFrom {
                id: String::from("B"),
                offset: Point2d::new(17, -161),
                from_id: String::from("A"),
            },
            Instruction::OffsetFrom {
                id: String::from("C"),
                offset: Point2d::new(-91, 60),
                from_id: String::from("D"),
            },
            Instruction::At {
                id: String::from("E"),
                location: Point2d::new(10_379, 13_888),
            },
            Instruction::OffsetFrom {
                id: String::from("G"),
                offset: Point2d::new(0, 0),
                from_id: String::from("H"),
            },
            Instruction::Between {
                id: String::from("SHOVEL"),
                start_id: String::from("F"),
                end_id: String::from("C"),
            },
            Instruction::At {
                id: String::from("F"),
                location: Point2d::new(9_960, 13_817),
            },
            Instruction::Between {
                id: String::from("D"),
                start_id: String::from("E"),
                end_id: String::from("B"),
            },
        ];

        let result: Vec<Instruction> = inputs.into_iter().filter_map(|s| s.parse().ok()).collect();

        assert_eq!(result, expected);
    }

    #[test]
    fn test_map_solve_shovel() {
        let map = Map::from(&[
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ]);

        let expected = Point2d::new(10_185, 13_797);

        let result = map.solve("SHOVEL");

        assert_eq!(result, expected);
    }

    #[test]
    fn test_map_solve_shovel_with_swapping_offset() {
        let map = Map::from(&[
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "D is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ]);

        let expected = Point2d::new(10_501, 13_717);

        let result = map.solve("H");

        assert_eq!(result, expected);
    }

    #[test]
    fn test_map_solve_shovel_with_swapping_between_start_id() {
        let map = Map::from(&[
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "E is between D and B",
        ]);

        let expected = Point2d::new(10_135, 14_230);

        let result = map.solve("D");

        assert_eq!(result, expected);
    }

    #[test]
    fn test_map_solve_shovel_with_swapping_between_end_id() {
        let map = Map::from(&[
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "E is between B and D",
        ]);

        let expected = Point2d::new(10_135, 14_230);

        let result = map.solve("D");

        assert_eq!(result, expected);
    }
}
