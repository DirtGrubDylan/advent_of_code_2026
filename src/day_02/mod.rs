mod robot;

use crate::util::file_reader::to_string_vector;
use robot::Waypoint;
use std::cmp::Reverse;

pub fn run() {
    let input = to_string_vector("inputs/day_02.txt")
        .first()
        .cloned()
        .expect("Input should have a single line");

    println!("Day 2 Part 1: {:?}", part_1(&input));
    println!("Day 2 Part 2: {:?}", part_2(&input));
}

fn part_1(input: &str) -> usize {
    input
        .chars()
        .map(Waypoint::from)
        .fold((Waypoint::Red, 0), |(current_point, steps), next_point| {
            (next_point, steps + current_point.distance_to(next_point))
        })
        .1
}

fn part_2(input: &str) -> usize {
    let start = Waypoint::Red;
    let mut points: Vec<char> = input.chars().collect();

    points.sort_by_key(|point| Reverse(start.distance_to(Waypoint::from(*point))));

    part_1(&points.iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part_1() {
        let inputs: Vec<&str> = vec!["obbvb", "roygbv", "vbgyor", "vvvvvv"];

        let results: Vec<usize> = inputs.into_iter().map(super::part_1).collect();

        assert_eq!(results, vec![16, 11, 30, 35]);
    }

    #[test]
    fn test_part_2() {
        let inputs: Vec<&str> = vec!["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];

        let results: Vec<usize> = inputs.into_iter().map(super::part_2).collect();

        assert_eq!(results, vec![32, 33, 55, 103]);
    }
}
