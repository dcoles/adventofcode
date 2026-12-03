//! Advent of Code 2026: Day 3
//! <https://adventofcode.com/2026/day/3>

use std::fs;

use aoc::grid::Grid;
use aoc::vector;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn main() {
    let input = Input::parse(&fs::read_to_string(INPUT_PATH).expect("failed to read input"));
    // Part 1
    println!("Part 1: {}", part1(&input));

    // Part 2
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &Input) -> usize {
    let trees = &input.trees;
    let mut count = 0;

    // grid iteration is in row-major order, thus y >= y0
    for (p0 @ [x0, y0], _) in trees.iter() {
        for (_p1 @ [x1, _y1], _) in trees
            .iter_from(vector::add(p0, [1, 0]))
            .take_while(|([_, y], _)| *y == y0)
        {
            let dx = x1 - x0;

            if trees.contains(vector::add(p0, [0, dx])) && trees.contains(vector::add(p0, [dx, dx]))
            {
                count += 1;
            }
        }
    }

    count
}

fn part2(input: &Input) -> usize {
    let trees = &input.trees;
    let mut count = 0;

    // grid iteration is in row-major order, thus y >= y0
    for (p0 @ [x0, y0], _) in trees.iter() {
        for (p1 @ [x1, y1], _) in trees
            .iter_from(vector::add(p0, [1, 0]))
            .filter(|([x, _], _)| *x > x0)
        {
            let [dx, dy] = [x1 - x0, y1 - y0];
            let r = [-dy, dx];

            if trees.contains(vector::add(p0, r)) && trees.contains(vector::add(p1, r)) {
                count += 1;
            }
        }
    }

    count
}

#[derive(Debug)]
struct Input {
    trees: Grid<()>,
}

impl Input {
    fn parse(s: &str) -> Self {
        let mut trees = Grid::default();

        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.trim_end().chars().enumerate() {
                if c == '#' {
                    trees.insert([x as isize, y as isize], ());
                }
            }
        }

        Self { trees }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const PART1_EXAMPLES: &[(&str, usize)] = &[
        (
            indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "},
            1,
        ),
        (
            indoc! {"
                .#..#
                .....
                .....
                .#..#
                .....
            "},
            1,
        ),
        (
            indoc! {"
                .....
                .....
                .##..
                .##..
                .....
            "},
            1,
        ),
        (
            indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "},
            1,
        ),
        (
            indoc! {"
                #..#
                .##.
                .##.
                #..#
            "},
            2,
        ),
        (
            indoc! {"
                #...#
                .....
                ..#.#
                .....
                #.#.#
            "},
            2,
        ),
        (
            indoc! {"
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
            "},
            2,
        ),
        (
            indoc! {"
                .##..
                .##.#
                .....
                #.##.
                ..##.
            "},
            2,
        ),
        (
            indoc! {"
                #.#.#
                .....
                #.#.#
                .....
                #.#.#
            "},
            5,
        ),
        (
            indoc! {"
                #####
                #####
                #####
                #####
                #####
            "},
            30,
        ),
    ];

    const PART2_EXAMPLES: &[(&str, usize)] = &[
        (
            indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "},
            1,
        ),
        (
            indoc! {"
                .#...
                ....#
                .....
                #....
                ...#.
            "},
            1,
        ),
        (
            indoc! {"
                ..#..
                .....
                #...#
                .....
                ..#..
            "},
            1,
        ),
        (
            indoc! {"
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            "},
            1,
        ),
        (
            indoc! {"
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            "},
            6,
        ),
        (
            indoc! {"
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            "},
            6,
        ),
        (
            indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "},
            5,
        ),
        (
            indoc! {"
                #######
                #######
                #######
                #######
                #######
                #######
                #######
            "},
            196,
        ),
    ];

    #[test]
    fn test_part1() {
        for (n, &(input, expected)) in PART1_EXAMPLES.iter().enumerate() {
            let input = Input::parse(input);

            assert_eq!(
                part1(&input),
                expected,
                "example {} ({expected} squares)",
                n + 1
            );
        }
    }

    #[test]
    fn test_part2() {
        for (n, &(input, expected)) in PART2_EXAMPLES.iter().enumerate() {
            let input = Input::parse(input);

            assert_eq!(
                part2(&input),
                expected,
                "example {} ({expected} squares)",
                n + 1
            );
        }
    }
}
