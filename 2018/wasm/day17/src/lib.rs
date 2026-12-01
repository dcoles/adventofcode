mod page;
mod util;

use wasm_bindgen::{prelude::*, Clamped};
use web_sys::ImageData;

use std::collections::{VecDeque, HashSet};
use std::io;
use std::ops::RangeInclusive;

use crate::util::sleep;

const WIDTH: usize = 300;
const OFFSET: usize = 300;
const SPRING: (usize, usize) = (500, 0);
const N_ITERATIONS: usize = 700;

#[wasm_bindgen]
pub async fn run(input: String) {
    let mut map = match read_input(&input) {
        Err(err) => {
            log!("ERROR: Failed to parse input: {}", err);
            return;
        },
        Ok(m) => m,
    };
    map.print();

    for _ in 0..N_ITERATIONS {
        map.tick();
        map.print();

        sleep(16).await;
    }

    let mut count_at_rest = 0;
    let mut count_hypothetical = 0;
    for y in map.ymin..=map.ymax {
        for x in 0..WIDTH {
            let tile = map.cells[y][x];
            if tile == '~' {
                count_at_rest += 1;
            } else if tile == '|' {
                count_hypothetical += 1;
            }
        }
    }

    log!("Water can reach {} tiles", count_at_rest + count_hypothetical);
    log!("There are {} water tiles at rest", count_at_rest);
}

fn read_input(input: &str) -> io::Result<Map> {
    let mut clay_ranges = Vec::new();
    let mut ymin = std::usize::MAX;
    let mut ymax = 0;
    for line in input.lines() {
        let (rx, ry) = parse_line(line)?;

        if *rx.start() < OFFSET || *rx.end() >= OFFSET + WIDTH {
            return Err(io::Error::new(io::ErrorKind::Other, format!("x={:?} is outside of {}..{}", rx, OFFSET, OFFSET + WIDTH)));
        }

        ymin = ymin.min(*ry.start());
        ymax = ymax.max(*ry.end());
        clay_ranges.push((rx, ry));
    }

    let mut cells: Vec<[char; WIDTH]> = Vec::new();
    for _y in 0..=ymax {
        cells.push(['.'; WIDTH]);
    }

    for (rx, ry) in &clay_ranges {
        for y in ry.clone() {
            for x in rx.clone() {
                cells[y][x-OFFSET] = '#';
            }
        }
    }

    // Water spring
    cells[SPRING.1][SPRING.0-OFFSET] = '+';

    Ok(Map { cells: cells, ymin, ymax })
}

/// Parse input of the format `x=495, y=2..7` or `y=7, x=495..501`.
fn parse_line(line: &str) -> io::Result<(RangeInclusive<usize>, RangeInclusive<usize>)> {
    let (first, second) = line.split_once(",").ok_or_else(|| io::Error::new(io::ErrorKind::Other, format!("failed to parse line {:?}", line)))?;
    let (first_var, first_value) = first.trim().split_once("=").ok_or_else(|| io::Error::new(io::ErrorKind::Other, format!("failed to parse {:?}", first)))?;
    let (_second_var, second_value) = second.trim().split_once("=").ok_or_else(|| io::Error::new(io::ErrorKind::Other, format!("failed to parse {:?}", second)))?;
    let (second_value_start, second_value_end) = second_value.split_once("..").ok_or_else(|| io::Error::new(io::ErrorKind::Other, format!("failed to parse range {:?}", second_value)))?;

    let first_value: usize = first_value.parse().map_err(|_| io::Error::new(io::ErrorKind::Other, format!("not a number {:?}", first_value)))?;
    let second_value_start: usize = second_value_start.parse().map_err(|_| io::Error::new(io::ErrorKind::Other, format!("not a number {:?}", second_value_start)))?;
    let second_value_end: usize = second_value_end.parse().map_err(|_| io::Error::new(io::ErrorKind::Other, format!("not a number {:?}", second_value_end)))?;

    let first_range = first_value..=first_value;
    let second_range = second_value_start..=second_value_end;
    if first_var.trim() == "x" {
        Ok((first_range, second_range))
    } else {
        Ok((second_range, first_range))
    }
}

struct Map {
    cells: Vec<[char; WIDTH]>,
    ymin: usize,
    ymax: usize,
}

type Pos = (usize, usize);

impl Map {
    fn print(&self) {
        let mut data = vec![0; 4 * WIDTH * (self.ymax + 1)];
        for (y, row) in self.cells.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                match cell {
                    '#' => {
                        data[4 * (y * WIDTH + x) + 0] = 0xff;
                        data[4 * (y * WIDTH + x) + 1] = 0x00;
                        data[4 * (y * WIDTH + x) + 2] = 0x00;
                        data[4 * (y * WIDTH + x) + 3] = 0xff;
                    },
                    '+' => {
                        data[4 * (y * WIDTH + x) + 0] = 0xff;
                        data[4 * (y * WIDTH + x) + 1] = 0xff;
                        data[4 * (y * WIDTH + x) + 2] = 0xff;
                        data[4 * (y * WIDTH + x) + 3] = 0xff;
                    }
                    '|' => {
                        data[4 * (y * WIDTH + x) + 0] = 0x00;
                        data[4 * (y * WIDTH + x) + 1] = 0xff;
                        data[4 * (y * WIDTH + x) + 2] = 0xff;
                        data[4 * (y * WIDTH + x) + 3] = 0xff;
                    },
                    '~' => {
                        data[4 * (y * WIDTH + x) + 0] = 0x00;
                        data[4 * (y * WIDTH + x) + 1] = 0x00;
                        data[4 * (y * WIDTH + x) + 2] = 0xff;
                        data[4 * (y * WIDTH + x) + 3] = 0xff;
                    }
                    _ => (),
                }
            }
        }

        let ctx = page::canvas_context_2d();

        let imagedata = match ImageData::new_with_u8_clamped_array(Clamped(&data), 300) {
            Err(err) => {
                log!("ERROR: Failed to create ImageData: {:?}", err);
                return;
            },
            Ok(d) => d,
        };

        ctx.put_image_data(&imagedata, 0.0, 0.0).unwrap();
    }

    fn tick(&mut self) {
        let mut seen = HashSet::new();
        let mut edge = VecDeque::new();

        edge.push_back(SPRING);

        while let Some(pos) = edge.pop_front() {
            seen.insert(pos);
            if self.get(pos) == '.' {
                self.set(pos, '|');
            }

            let new_tiles: Vec<Pos> = self.open_tiles(pos).into_iter().filter(|&p| ! seen.contains(&p)).collect();
            if new_tiles.is_empty() {
                // Fill
                let mut left = pos.0 - 1;
                while self.get((left, pos.1)) == '|' {
                    left -= 1;
                }
                let mut right = pos.0 + 1;
                while self.get((right, pos.1)) == '|' {
                    right += 1;
                }
                if self.get((left, pos.1)) == '#' && self.get((right, pos.1)) == '#' {
                    for x in left+1..right {
                        self.set((x, pos.1), '~')
                    }
                }
            }
            edge.extend(new_tiles);
        }
    }

    fn set(&mut self, pos: Pos, tile: char) {
        self.cells[pos.1][pos.0 - OFFSET] = tile;
    }

    fn get(&self, pos: Pos) -> char {
        self.cells[pos.1][pos.0 - OFFSET]
    }

    fn open_tiles(&self, pos: Pos) -> Vec<Pos> {
        let mut result = Vec::new();
        let below = below(pos);
        if self.valid(below) && ! occupied(self.get(below)) {
            result.push(below);
        } else if pos.1 < self.cells.len() - 1 {
            let left = left(pos);
            if self.valid(left) && ! occupied(self.get(left)) {
                result.push(left);
            }
            let right = right(pos);
            if self.valid(right) && ! occupied(self.get(right)) {
                result.push(right);
            }
        }

        result
    }

    fn valid(&self, pos: Pos) -> bool {
        OFFSET <= pos.0 && pos.0 < WIDTH + OFFSET && pos.1 < self.cells.len()
    }
}

fn below(pos: Pos) -> Pos {
    (pos.0, pos.1 + 1)
}

fn left(pos: Pos) -> Pos {
    (pos.0 - 1, pos.1)
}

fn right(pos: Pos) -> Pos {
    (pos.0 + 1, pos.1)
}

fn occupied(tile: char) -> bool {
    tile == '#' || tile == '~'
}
