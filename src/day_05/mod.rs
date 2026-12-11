mod microwave;

use crate::util::file_reader::to_string_vector;

pub fn run() {
    let input = to_string_vector("inputs/day_05.txt");

    println!("Day 5 Part 1: {:?}", part_1(&input));
    println!("Day 5 Part 2: {:?}", part_2(&input));
}

fn part_1(_input: &[String]) -> usize {
    unimplemented!()
}

fn part_2(_input: &[String]) -> usize {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part_1() {
        unimplemented!()
    }

    #[test]
    fn test_part_2() {
        unimplemented!()
    }
}
