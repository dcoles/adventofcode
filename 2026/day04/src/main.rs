//! Advent of Code 2026: Day 4
//! <https://adventofcode.com/2026/day/4>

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
    input.values.iter().map(|b| min_instructions(b)).sum()
}

fn part2(input: &Input) -> usize {
    let barcode = input.values.join("");

    min_instructions(&barcode)
}

fn min_instructions(barcode: &str) -> usize {
    let barcode_length = barcode.chars().count();

    'outer: for n in 1..barcode_length {
        let mut buckets: Vec<Option<char>> = vec![None; n];

        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue;
            }

            if *buckets[i % n].get_or_insert(c) != c {
                continue 'outer;
            }
        }

        return n;
    }

    barcode_length
}

#[derive(Debug)]
struct Input {
    values: Vec<String>,
}

impl Input {
    fn parse(s: &str) -> Self {
        let values = s.lines().map(str::to_owned).collect();

        Self { values }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE1: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "};

    const EXAMPLE2: &str = indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "};

    #[test]
    fn test_min_instructions_1() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn test_min_instructions_2() {
        assert_eq!(min_instructions("?rv"), 2);
    }

    #[test]
    fn test_min_instructions_3() {
        assert_eq!(min_instructions("o??v???y"), 5);
    }

    #[test]
    fn test_min_instructions_4() {
        assert_eq!(min_instructions("??bg?v??"), 4);
    }

    #[test]
    fn test_min_instructions_5() {
        assert_eq!(min_instructions("??b?????"), 1);
    }

    #[test]
    fn test_min_instructions_6() {
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn test_part1() {
        let input = Input::parse(EXAMPLE1);

        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn test_part2() {
        let input = Input::parse(EXAMPLE2);

        assert_eq!(part2(&input), 16);
    }
}
