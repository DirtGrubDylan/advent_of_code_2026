mod lights;

use crate::util::file_reader::to_string_vector;
use crate::util::point_2d::Point2d;

use std::collections::HashMap;

use lights::Lights;

pub fn run() {
    let input = to_string_vector("inputs/day_06.txt");

    let set_id_locations = HashMap::from([
        (1, Point2d::new(47, 30)),
        (2, Point2d::new(29, 59)),
        (3, Point2d::new(56, 35)),
    ]);

    println!("Day 6 Part 1: {:?}", part_1(&input));
    println!(
        "Day 6 Part 2: {:?}",
        part_2(&input, 2026, &set_id_locations)
    );
}

fn part_1(input: &[String]) -> usize {
    let lights = Lights::from(input);

    lights.middle_light_id()
}

fn part_2(
    input: &[String],
    desired_id: usize,
    set_id_locations: &HashMap<usize, Point2d<i32>>,
) -> Point2d<i32> {
    let lights = Lights::from(input);

    lights
        .id_locations_oriented_around(set_id_locations)
        .get(&desired_id)
        .copied()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = vec![
            String::from("7-8"),
            String::from("6-9,8"),
            String::from("1-4,6"),
            String::from("5-7,6,2"),
            String::from("9-2,4"),
            String::from("3-1"),
            String::from("8-3"),
        ];

        assert_eq!(part_1(&input), 6);
    }

    #[test]
    fn test_part_2() {
        let input = vec![
            String::from("7-8"),
            String::from("6-9,8"),
            String::from("1-4,6"),
            String::from("5-7,6,2"),
            String::from("9-2,4"),
            String::from("3-1"),
            String::from("8-3"),
        ];

        let set_id_locations = HashMap::from([
            (1, Point2d::new(11, 20)),
            (2, Point2d::new(10, 22)),
            (3, Point2d::new(12, 20)),
        ]);

        assert_eq!(part_2(&input, 7, &set_id_locations), Point2d::new(12, 22));
    }
}
