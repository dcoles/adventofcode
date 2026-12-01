//! Advent of Code 2026: Day 1
//! <https://adventofcode.com/2026/day/1>

use std::fs;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn main() {
    let input = Input::parse(&fs::read_to_string(INPUT_PATH).expect("failed to read input"));
    println!("{input:?}");

    // Part 1
    println!("Part 1: {}", part1(&input));

    // Part 2
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &Input) -> usize {
    0
}

fn part2(input: &Input) -> usize {
    0
}

#[derive(Debug)]
struct Input {
    values: Vec<String>,
}

impl Input {
    fn parse(s: &str) -> Self {
        let values = s.lines().map(|line| {
            // TODO
            line.to_string()
        }).collect();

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

        assert_eq!(part1(&input), usize::MAX);
    }

    #[test]
    fn test_part2() {
        let input = Input::parse(EXAMPLE1);

        assert_eq!(part2(&input), usize::MAX);
    }
}
