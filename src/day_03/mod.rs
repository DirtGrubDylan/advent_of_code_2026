mod forest;

use crate::util::file_reader::to_string_vector;
use crate::util::point_2d::Point2d;
use forest::Forest;
use std::collections::HashSet;

pub fn run() {
    let input = to_string_vector("inputs/day_03.txt");

    println!("Day 3 Part 1: {:?}", part_1(&input));
    println!("Day 3 Part 2: {:?}", part_2(&input));
}

fn part_1(input: &[String]) -> usize {
    let forest = Forest::from(input);

    let tree_locations = forest.tree_locations();

    let mut number_of_squares = 0;

    for location in &tree_locations {
        for square_size in 1..forest.width() {
            let corners = get_corners(*location, square_size);

            if corners.is_subset(&tree_locations) {
                number_of_squares += 1;
            }
        }
    }

    number_of_squares
}

fn part_2(input: &[String]) -> usize {
    let forest = Forest::from(input);

    let tree_locations = forest.tree_locations();

    let mut number_of_squares = 0;

    for location in &tree_locations {
        for square_size in 1..forest.width() {
            for corners in get_all_rotated_corners(*location, square_size) {
                if corners.is_subset(&tree_locations) {
                    number_of_squares += 1;
                }
            }
        }
    }

    number_of_squares
}

fn get_corners(top_left: Point2d<i32>, square_size: i32) -> HashSet<Point2d<i32>> {
    HashSet::from([
        top_left,
        top_left + Point2d::new(square_size, 0),
        top_left + Point2d::new(0, square_size),
        top_left + Point2d::new(square_size, square_size),
    ])
}

fn get_all_rotated_corners(top_left: Point2d<i32>, square_size: i32) -> Vec<HashSet<Point2d<i32>>> {
    (0..square_size)
        .map(|offset| {
            HashSet::from([
                top_left,
                top_left + Point2d::new(square_size - offset, offset),
                top_left + Point2d::new(-offset, square_size - offset),
                top_left + Point2d::new(square_size - 2 * offset, square_size),
            ])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_corners() {
        let expected = vec![
            HashSet::from([
                Point2d::new(0, 0),
                Point2d::new(1, 0),
                Point2d::new(0, 1),
                Point2d::new(1, 1),
            ]),
            HashSet::from([
                Point2d::new(0, 0),
                Point2d::new(2, 0),
                Point2d::new(0, 2),
                Point2d::new(2, 2),
            ]),
            HashSet::from([
                Point2d::new(1, 0),
                Point2d::new(4, 0),
                Point2d::new(1, 3),
                Point2d::new(4, 3),
            ]),
            HashSet::from([
                Point2d::new(0, 1),
                Point2d::new(1, 1),
                Point2d::new(0, 2),
                Point2d::new(1, 2),
            ]),
            HashSet::from([
                Point2d::new(1, 1),
                Point2d::new(3, 1),
                Point2d::new(1, 3),
                Point2d::new(3, 3),
            ]),
        ];

        let results = vec![
            get_corners(Point2d::new(0, 0), 1),
            get_corners(Point2d::new(0, 0), 2),
            get_corners(Point2d::new(1, 0), 3),
            get_corners(Point2d::new(0, 1), 1),
            get_corners(Point2d::new(1, 1), 2),
        ];

        assert_eq!(results, expected);
    }

    #[test]
    fn test_get_all_rotated_corners() {
        let expected_size_1 = vec![HashSet::from([
            Point2d::new(0, 0),
            Point2d::new(1, 0),
            Point2d::new(0, 1),
            Point2d::new(1, 1),
        ])];

        let expected_size_2 = vec![
            HashSet::from([
                Point2d::new(0, 0),
                Point2d::new(2, 0),
                Point2d::new(0, 2),
                Point2d::new(2, 2),
            ]),
            HashSet::from([
                Point2d::new(0, 0),
                Point2d::new(1, 1),
                Point2d::new(-1, 1),
                Point2d::new(0, 2),
            ]),
        ];

        let expected_size_3 = vec![
            HashSet::from([
                Point2d::new(1, 0),
                Point2d::new(4, 0),
                Point2d::new(1, 3),
                Point2d::new(4, 3),
            ]),
            HashSet::from([
                Point2d::new(1, 0),
                Point2d::new(3, 1),
                Point2d::new(0, 2),
                Point2d::new(2, 3),
            ]),
            HashSet::from([
                Point2d::new(1, 0),
                Point2d::new(2, 2),
                Point2d::new(-1, 1),
                Point2d::new(0, 3),
            ]),
        ];

        assert_eq!(
            get_all_rotated_corners(Point2d::new(0, 0), 1),
            expected_size_1
        );
        assert_eq!(
            get_all_rotated_corners(Point2d::new(0, 0), 2),
            expected_size_2
        );
        assert_eq!(
            get_all_rotated_corners(Point2d::new(1, 0), 3),
            expected_size_3
        );
    }

    #[test]
    fn test_part_1() {
        let one_square = vec![
            String::from("#.###"),
            String::from(".##.#"),
            String::from("##.##"),
            String::from(".#.#."),
            String::from(".##.#"),
        ];
        let two_squares = vec![
            String::from("#..#"),
            String::from(".##."),
            String::from(".##."),
            String::from("#..#"),
        ];
        let five_squares = vec![
            String::from("#.#.#"),
            String::from("....."),
            String::from("#.#.#"),
            String::from("....."),
            String::from("#.#.#"),
        ];
        let thirty_squares = vec![
            String::from("#####"),
            String::from("#####"),
            String::from("#####"),
            String::from("#####"),
            String::from("#####"),
        ];

        assert_eq!(part_1(&one_square), 1);
        assert_eq!(part_1(&two_squares), 2);
        assert_eq!(part_1(&five_squares), 5);
        assert_eq!(part_1(&thirty_squares), 30);
    }

    #[test]
    fn test_part_2() {
        let one_square_1 = vec![
            String::from(".#..."),
            String::from("....#"),
            String::from("....."),
            String::from("#...."),
            String::from("...#."),
        ];
        let one_square_2 = vec![
            String::from("....#.."),
            String::from("......."),
            String::from("#......"),
            String::from("......."),
            String::from("......#"),
            String::from("......."),
            String::from("..#...."),
        ];
        let five_squares = vec![
            String::from("#.###"),
            String::from(".##.#"),
            String::from("##.##"),
            String::from(".#.#."),
            String::from(".##.#"),
        ];
        let six_squares_1 = vec![
            String::from("#..#..#"),
            String::from("......."),
            String::from("......."),
            String::from("#..#..#"),
            String::from("......."),
            String::from("......."),
            String::from("#..#..#"),
        ];
        let six_squares_2 = vec![
            String::from("..#...."),
            String::from("....#.."),
            String::from(".#....#"),
            String::from("...#..."),
            String::from("#....#."),
            String::from("..#...."),
            String::from("....#.."),
        ];
        let one_ninety_six_squares = vec![
            String::from("#######"),
            String::from("#######"),
            String::from("#######"),
            String::from("#######"),
            String::from("#######"),
            String::from("#######"),
            String::from("#######"),
        ];

        assert_eq!(part_2(&one_square_1), 1);
        assert_eq!(part_2(&one_square_2), 1);
        assert_eq!(part_2(&five_squares), 5);
        assert_eq!(part_2(&six_squares_1), 6);
        assert_eq!(part_2(&six_squares_2), 6);
        assert_eq!(part_2(&one_ninety_six_squares), 196);
    }
}
