mod forest;

use crate::util::file_reader::to_string_vector;

pub fn run() {
    let input = to_string_vector("inputs/day_03.txt");

    println!("Day 3 Part 1: {:?}", part_1(&input));
    println!("Day 3 Part 2: {:?}", part_2(&input));
}

fn part_1(_input: &[String]) -> usize {
    unimplemented!()
}

fn part_2(_input: &[String]) -> usize {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "not implemented")]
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
