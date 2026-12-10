mod barcode;

use crate::util::file_reader::to_string_vector;
use barcode::Barcode;

pub fn run() {
    let input = to_string_vector("inputs/day_04.txt");

    println!("Day 4 Part 1: {:?}", part_1(&input));
    println!("Day 4 Part 2: {:?}", part_2(&input));
}

fn part_1(input: &[String]) -> usize {
    input
        .iter()
        .filter_map(|s| s.parse::<Barcode>().ok())
        .flat_map(|barcode| barcode.get_shortest_sequence())
        .count()
}

fn part_2(input: &[String]) -> usize {
    input
        .concat()
        .parse::<Barcode>()
        .unwrap()
        .get_shortest_sequence()
        .len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = to_string_vector("test_inputs/day_04.txt");

        let result = part_1(&input);

        assert_eq!(result, 31);
    }

    #[test]
    fn test_part_2() {
        let input = to_string_vector("test_inputs/day_04.txt");

        let result = part_2(&input);

        assert_eq!(result, 16);
    }
}
