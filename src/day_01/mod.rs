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

    println!("Day 1 Part 1: {:?}", part_1(&input));
    println!("Day 1 Part 2: {:?}", part_2(&input));
}

fn part_1(input: &[Container]) -> usize {
    let mut counter = HashMap::new();

    for container in input {
        counter
            .entry(container)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    println!("Input: {input:?}");
    println!("Hashmap: {counter:?}");

    let mut btree_counter: BTreeMap<usize, Vec<&Container>> = BTreeMap::new();

    for (container, count) in &counter {
        btree_counter
            .entry(*count)
            .and_modify(|list| list.push(container))
            .or_insert(vec![container]);
    }

    println!("BTree: {btree_counter:?}");

    btree_counter
        .into_values()
        .rev()
        .flatten()
        .take(3)
        .fold(1, |acc, container| acc * container.id())
}

fn part_2(_input: &[Container]) -> isize {
    unimplemented!("not implemented")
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

        assert_eq!(part_1(&input), 186_276);
    }

    #[test]
    #[should_panic(expected = "not implemented")]
    fn test_part_2() {
        unimplemented!("not implemented")
    }
}
