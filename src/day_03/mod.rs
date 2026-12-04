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

fn part_2(_input: &[String]) -> usize {
    unimplemented!()
}

fn get_corners(top_left: Point2d<i32>, square_size: i32) -> HashSet<Point2d<i32>> {
    HashSet::from([
        top_left,
        top_left + Point2d::new(square_size, 0),
        top_left + Point2d::new(0, square_size),
        top_left + Point2d::new(square_size, square_size),
    ])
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
    fn test_part_1() {
        let one_square: Vec<String> = vec![
            String::from("#.###"),
            String::from(".##.#"),
            String::from("##.##"),
            String::from(".#.#."),
            String::from(".##.#"),
        ];
        let two_square: Vec<String> = vec![
            String::from("#..#"),
            String::from(".##."),
            String::from(".##."),
            String::from("#..#"),
        ];
        let five_square: Vec<String> = vec![
            String::from("#.#.#"),
            String::from("....."),
            String::from("#.#.#"),
            String::from("....."),
            String::from("#.#.#"),
        ];
        let thirty_square: Vec<String> = vec![
            String::from("#####"),
            String::from("#####"),
            String::from("#####"),
            String::from("#####"),
            String::from("#####"),
        ];

        assert_eq!(part_1(&one_square), 1);
        assert_eq!(part_1(&two_square), 2);
        assert_eq!(part_1(&five_square), 5);
        assert_eq!(part_1(&thirty_square), 30);
    }

    #[test]
    #[should_panic(expected = "not implemented")]
    fn test_part_2() {
        unimplemented!()
    }
}
