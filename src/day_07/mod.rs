use crate::util::file_reader::to_string_vector;

// https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=15028d42f18226d4e7151c8fcd04491c

pub fn run() {
    let input = to_string_vector("inputs/day_07.txt");

    println!("Day 7 Part 1: {:?}", part_1(&input));
    println!("Day 7 Part 2: {:?}", part_2(&input));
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
