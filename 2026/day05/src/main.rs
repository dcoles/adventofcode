//! Advent of Code 2026: Day 5
//! <https://adventofcode.com/2026/day/5>

use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
const MAX_DISPLAY: usize = 9999;

fn main() {
    let input = Input::parse(&fs::read_to_string(INPUT_PATH).expect("failed to read input"));

    // Part 1
    println!("Part 1: {}", part1(&input));

    // Part 2
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &Input) -> usize {
    let mut reachable: HashSet<usize> = HashSet::new();

    let mut edge: Vec<(usize, usize)> = vec![(0, 0)];
    while let Some((value, presses)) = edge.pop() {
        reachable.insert(value);

        if presses < 3 {
            for &button in &input.buttons {
                let new_value = calculate(value, button);

                edge.push((new_value, presses + 1));
            }
        }
    }

    reachable.into_iter().sum()
}

fn part2(input: &Input) -> usize {
    let mut reachable: HashSet<usize> = HashSet::from([0]);

    let mut edge: Vec<usize> = vec![0];
    while let Some(value) = edge.pop() {
        for &button in &input.buttons {
            let new_value = calculate(value, button);

            if reachable.insert(new_value) {
                edge.push(new_value);
            }
        }
    }

    reachable.into_iter().sum()
}

fn calculate(value: usize, button: Button) -> usize {
    let new_value = match button {
        Button::Append(x) => value * 10 + x,
        Button::Multiply(x) => value * x,
        Button::Divide(x) => value / x,
        Button::Replace(a, b) => {
            let a = a.to_string();
            let b = b.to_string();

            value.to_string().replace(&a, &b).parse().unwrap()
        }
        Button::Octal => format!("{value:o}").parse().unwrap(),
        Button::Backspace => value / 10,
    };

    if new_value <= MAX_DISPLAY {
        new_value
    } else {
        value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

#[derive(Debug)]
struct ParseButtonError;

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let button = match s.as_bytes() {
            &[b'[', c, b']'] => Button::Append(digit(c)),
            &[b'[', b'*', c, b']'] => Button::Multiply(digit(c)),
            &[b'[', b'/', c, b']'] => Button::Divide(digit(c)),
            &[b'[', a, b'-', b'>', b, b']'] => {
                let a = digit(a);
                let b = digit(b);

                Button::Replace(a, b)
            }
            b"[oct]" => Button::Octal,
            b"[bksp]" => Button::Backspace,
            _ => return Err(ParseButtonError),
        };

        Ok(button)
    }
}

fn digit(c: u8) -> usize {
    char::from(c)
        .to_digit(10)
        .map(|x| x as usize)
        .unwrap_or_else(|| panic!("invalid digit: {c:?}"))
}

#[derive(Debug)]
struct Input {
    buttons: Vec<Button>,
}

impl Input {
    fn parse(s: &str) -> Self {
        let buttons = s
            .split_ascii_whitespace()
            .map(|s| s.parse().expect("should be valid button"))
            .collect();

        Self { buttons }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        let input = Input::parse(EXAMPLE1);

        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn test_part2() {
        let input = Input::parse(EXAMPLE1);

        assert_eq!(part2(&input), 35332647);
    }
}
