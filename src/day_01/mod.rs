mod supplies;

use std::collections::{BTreeMap, HashMap};

use crate::util::file_reader::to_string_vector;
use supplies::Container;

pub fn run() {
    let input: Vec<Container> = to_string_vector("inputs/day_01.txt")
        .iter()
        .map(|line| {
            line.parse()
                .unwrap_or_else(|_| panic!("Cannot parse line: {line}"))
        })
        .collect();

    let btree_counter = to_btree_counter(&input);

    println!("Day 1 Part 1: {:?}", part_1(&btree_counter));
    println!("Day 1 Part 2: {:?}", part_2(&btree_counter));
}

fn part_1(input: &BTreeMap<usize, Vec<Container>>) -> usize {
    input
        .values()
        .rev()
        .flatten()
        .take(3)
        .fold(1, |acc, container| acc * container.id())
}

fn part_2(input: &BTreeMap<usize, Vec<Container>>) -> usize {
    input
        .values()
        .flatten()
        .take(3)
        .fold(1, |acc, container| acc * container.id())
}

fn to_btree_counter(input: &[Container]) -> BTreeMap<usize, Vec<Container>> {
    let mut counter = HashMap::new();

    for container in input {
        counter
            .entry(container)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut btree_counter: BTreeMap<usize, Vec<Container>> = BTreeMap::new();

    for (&container, count) in counter {
        btree_counter
            .entry(count)
            .and_modify(|list| list.push(container))
            .or_insert(vec![container]);
    }

    btree_counter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input: Vec<Container> = to_string_vector("test_inputs/day_01.txt")
            .iter()
            .map(|line| {
                line.parse()
                    .unwrap_or_else(|_| panic!("Cannot parse line: {line}"))
            })
            .collect();

        assert_eq!(part_1(&to_btree_counter(&input)), 186_276);
    }

    #[test]
    fn test_part_2() {
        let input: Vec<Container> = to_string_vector("test_inputs/day_01.txt")
            .iter()
            .map(|line| {
                line.parse()
                    .unwrap_or_else(|_| panic!("Cannot parse line: {line}"))
            })
            .collect();

        assert_eq!(part_2(&to_btree_counter(&input)), 193_050);
    }
}
