//! Advent of Code 2026: Day 2
//! <https://adventofcode.com/2026/day/2>

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
const N_COLORS: usize = 6;

fn main() {
    let input = Input::parse(&fs::read_to_string(INPUT_PATH).expect("failed to read input"));

    // Part 1
    println!("Part 1: {}", part1(&input));

    // Part 2
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &Input) -> usize {
    let mut pos = 0;

    for &x in &input.values {
        pos += offset(pos, x);
    }

    pos
}

fn part2(input: &Input) -> usize {
    let mut counts = frequencies(&input.values);
    let mut pos = 0;

    while !counts.is_empty() {
        let x = counts
            .keys()
            .copied()
            .max_by_key(|&x| offset(pos, x))
            .unwrap();

        let Entry::Occupied(mut entry) = counts.entry(x) else {
            unreachable!();
        };

        *entry.get_mut() -= 1;

        if *entry.get() == 0 {
            entry.remove();
        }

        pos += offset(pos, x);
    }

    pos
}

fn frequencies(values: &[usize]) -> BTreeMap<usize, usize> {
    let mut counts = BTreeMap::new();

    for &x in values {
        *counts.entry(x).or_default() += 1;
    }

    counts
}

fn offset(pos: usize, x: usize) -> usize {
    match (x + N_COLORS - pos % N_COLORS) % N_COLORS {
        0 => N_COLORS,
        n => n,
    }
}

#[derive(Debug)]
struct Input {
    values: Vec<usize>,
}

impl Input {
    fn parse(s: &str) -> Self {
        let values = s
            .trim_end()
            .chars()
            .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("unknown colour: {c:?}"),
            })
            .collect();

        Self { values }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_EXAMPLE1: &str = "roygbv";
    const PART1_EXAMPLE2: &str = "vbgyor";
    const PART1_EXAMPLE3: &str = "vvvvvv";

    #[test]
    fn test_part1_example1() {
        let input = Input::parse(PART1_EXAMPLE1);
        assert_eq!(part1(&input), 11);
    }

    #[test]
    fn test_part1_example2() {
        let input = Input::parse(PART1_EXAMPLE2);
        assert_eq!(part1(&input), 30);
    }

    #[test]
    fn test_part1_example3() {
        let input = Input::parse(PART1_EXAMPLE3);
        assert_eq!(part1(&input), 35);
    }

    const PART2_EXAMPLE1: &str = "vrvbvg";
    const PART2_EXAMPLE2: &str = "groovyyoyo";
    const PART2_EXAMPLE3: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_part2_example1() {
        let input = Input::parse(PART2_EXAMPLE1);
        assert_eq!(part2(&input), 33);
    }

    #[test]
    fn test_part2_example2() {
        let input = Input::parse(PART2_EXAMPLE2);
        assert_eq!(part2(&input), 55);
    }

    #[test]
    fn test_part2_example3() {
        let input = Input::parse(PART2_EXAMPLE3);
        assert_eq!(part2(&input), 103);
    }
}
