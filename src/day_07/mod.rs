mod map;

use crate::util::file_reader::to_string_vector;

use map::Map;

pub fn run() {
    let input = to_string_vector("inputs/day_07.txt");

    println!("Day 7 Part 1: {:?}", part_1(&input));
    println!("Day 7 Part 2: {:?}", part_2(&input));
}

fn part_1(input: &[String]) -> (isize, isize) {
    let map = Map::from(input);

    let solution = map.solve("SHOVEL");

    (solution.x, solution.y)
}

fn part_2(input: &[String]) -> (isize, isize) {
    let map = Map::from(input);

    let solution = map.solve("X");

    (solution.x, solution.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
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

        let expected = (10_185, 13_797);

        let result = part_1(&inputs);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_part_2() {
        let inputs = [
            String::from("A is at 10606,13707"),
            String::from("B is +17,-161 from A"),
            String::from("X is -91,+60 from D"),
            String::from("E is at 10379,13888"),
            String::from("G is +0,-0 from H"),
            String::from("SHOVEL is between F and X"),
            String::from("F is at 9960,13817"),
            String::from("D is between E and B"),
        ];

        let expected = (10_410, 13_777);

        let result = part_2(&inputs);

        assert_eq!(result, expected);
    }
}
