mod microwave;

use crate::util::file_reader::to_string_vector;
use microwave::Microwave;

pub fn run() {
    let input = to_string_vector("inputs/day_05.txt")
        .first()
        .cloned()
        .unwrap();

    println!("Day 5 Part 1: {:?}", part_1(&input));
    println!("Day 5 Part 2: {:?}", part_2(&input));
}

fn part_1(input: &str) -> usize {
    let microwave: Microwave = input.parse().unwrap();

    microwave.all_possible_displays(Some(3)).iter().sum()
}

fn part_2(input: &str) -> usize {
    let microwave: Microwave = input.parse().unwrap();

    microwave.all_possible_displays(None).iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4_268);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35_332_647);
    }
}
