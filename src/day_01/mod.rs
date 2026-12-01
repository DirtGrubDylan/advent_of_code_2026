use crate::util::file_reader::to_string_vector;

pub fn run() {
    let input = to_string_vector("inputs/day_01.txt");

    println!("Day 1 Part 1: {:?}", part_1(&input));
    println!("Day 1 Part 2: {:?}", part_2(&input));
}

fn part_1(_input: &[String]) -> isize {
    unimplemented!("not implemented")
}

fn part_2(_input: &[String]) -> isize {
    unimplemented!("not implemented")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "not implemented")]
    fn test_part_1() {
        let input: Vec<String> = to_string_vector("test_inputs/day_01.txt");

        assert_eq!(part_1(&input), 186_276);
    }

    #[test]
    #[should_panic(expected = "not implemented")]
    fn test_part_2() {
        unimplemented!("not implemented")
    }
}
