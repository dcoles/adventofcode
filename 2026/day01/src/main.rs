//! Advent of Code 2026: Day 1
//! <https://adventofcode.com/2026/day/1>

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fs;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn main() {
    let input = Input::parse(&fs::read_to_string(INPUT_PATH).expect("failed to read input"));

    // Part 1
    println!("Part 1: {}", part1(&input));

    // Part 2
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &Input) -> usize {
    let counts = frequencies(&input.values);

    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|&(_, count)| Reverse(count));

    counts.iter().take(3).map(|&(value, _)| value).product()
}

fn part2(input: &Input) -> usize {
    let counts = frequencies(&input.values);

    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|&(_, count)| count);

    counts.iter().take(3).map(|&(value, _)| value).product()
}

fn frequencies(values: &[usize]) -> BTreeMap<usize, usize> {
    let mut counts = BTreeMap::new();

    for &value in values {
        *counts.entry(value).or_default() += 1;
    }

    counts
}

#[derive(Debug)]
struct Input {
    values: Vec<usize>,
}

impl Input {
    fn parse(s: &str) -> Self {
        let values = s
            .lines()
            .map(|line| line.parse().expect("input should be integer"))
            .collect();

        Self { values }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = include_str!("../example1.txt");

    #[test]
    fn test_part1() {
        let input = Input::parse(EXAMPLE1);

        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = Input::parse(EXAMPLE1);

        assert_eq!(part2(&input), 193050);
    }
}
