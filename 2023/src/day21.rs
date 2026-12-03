use aoc_runner_derive::aoc;
use core::panic;
use indicatif::{ProgressBar, ProgressStyle};
use itertools::Itertools;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::str::Lines;

// PARSE

type Position = (isize, isize);
type WrappedPosition = (usize, usize);
type Offset = (isize, isize);

#[derive(Debug, Clone)]
struct MapTile {
    c: char,
}

impl MapTile {
    fn new(c: char) -> Self {
        Self { c }
    }
}

struct GardenMap {
    map: Vec<Vec<MapTile>>,
    start: Position,
}

impl From<Lines<'_>> for GardenMap {
    fn from(lines: Lines<'_>) -> Self {
        let map = lines
            .map(|line| line.chars().map(|c| MapTile::new(c)).collect())
            .collect();
        let mut new = Self { map, start: (0, 0) };
        new.find_start();
        new
    }
}

const ADJACENCIES: [Offset; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

impl GardenMap {
    fn wrap_pos(&self, pos: &Position) -> WrappedPosition {
        let (width, height) = (self.width() as isize, self.height() as isize);
        (
            if pos.0 < 0 {
                (pos.0 + (-pos.0 / width + 1) * width) as usize % self.width()
            } else {
                pos.0 as usize % self.width()
            },
            if pos.1 < 0 {
                (pos.1 + (-pos.1 / height + 1) * height) as usize % self.height()
            } else {
                pos.1 as usize % self.height()
            },
        )
    }
    fn width(&self) -> usize {
        self.map[0].len()
    }
    fn height(&self) -> usize {
        self.map.len()
    }
    fn at(&self, pos: &Position) -> &MapTile {
        let pos = self.wrap_pos(pos);
        &self.map[pos.1][pos.0]
    }
    // return the valid 'moves' from pos
    fn adjacent_to(&self, pos: &Position) -> Vec<Position> {
        ADJACENCIES
            .iter()
            .filter_map(|ofs| self.offset_pos(pos, ofs))
            .filter(|pos| self.at(pos).c != '#')
            .collect()
    }
    fn offset_pos(&self, pos: &Position, ofs: &Offset) -> Option<Position> {
        let new_pos = (pos.0 as isize + ofs.0, pos.1 as isize + ofs.1);
        return Some((new_pos.0, new_pos.1));
    }
    fn find_start(&mut self) {
        for (y, row) in self.map.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if tile.c == 'S' {
                    self.start = (x as isize, y as isize);
                    return;
                }
            }
        }
        panic!("didn't find the start square!");
    }
    fn distances(&self, from: &Position, n: usize) -> HashMap<Position, usize> {
        let mut map = HashMap::new();
        let mut q = VecDeque::new();

        q.push_back((*from, 0));

        while let Some((next, dist)) = q.pop_front() {
            if dist > n {
                continue;
            }
            if !map.contains_key(&next) {
                map.insert(next, dist);
                for adj in self.adjacent_to(&next) {
                    q.push_back((adj, dist + 1))
                }
            }
        }
        map
    }
    fn reachable_after(&mut self, from: &Position, n: usize) -> u64 {
        let distances = self.distances(from, n);

        distances.values().filter(|d| **d <= n && **d % 2 == n % 2).count() as u64
    }
    fn reachable_count_after(&mut self, from: &Position, n: usize) -> u64 {
        let dim = self.width() as f64;
        let target_mod = (n % self.width()) as f64;
        let x_values: Vec<f64> = vec![target_mod, target_mod + dim, target_mod + 2. * dim];
        let y_values: Vec<f64> = x_values
            .iter()
            .map(|n| self.reachable_after(from, *n as usize) as f64)
            .collect();

        let coeffs = polyfit_rs::polyfit_rs::polyfit(&x_values, &y_values, 2).unwrap();
        // println!("values: x: {:?} y: {:?}", x_values, y_values);
        // println!("coefficients: {:?}", coeffs);

        let f_n = n as f64;
        let result = coeffs[0] + coeffs[1] * f_n + coeffs[2] * f_n.powf(2.0);

        result.round() as u64
    }
    #[allow(unused)]
    fn draw_with_bounds(&self, from: &Position, to: &Position) {
        for row in from.1..to.1 + 1 {
            for col in from.0..to.0 + 1 {
                print!("{}", self.at(&(col, row)).c);
            }
            println!();
        }
    }
}

// fn print_visited(map: &GardenMap, visited: &Vec<Vec<bool>>) {
//     for (y, row) in visited.iter().enumerate() {
//         for (x, cell) in row.iter().enumerate() {
//             print!("{}", if *cell { 'O' } else { map.at(&(x, y)).c });
//         }
//         println!();
//     }
// }

// PROBLEM 1 solution

fn problem1_impl(input: &str, n: usize) -> u64 {
    let mut map = GardenMap::from(input.lines());
    // println!("map: {:?} start: {:?}", map.map, &map.start);
    // map.draw_with_bounds(
    //     &(-(map.width() as isize), -(map.height() as isize)),
    //     &(map.width() as isize * 2 + 1, map.height() as isize * 2 + 1),
    // );
    let start = map.start;
    map.reachable_after(&start, n)
}

#[aoc(day21, part1)]
fn part1(input: &str) -> u64 {
    problem1_impl(input, 64)
}

// PROBLEM 2 solution
#[aoc(day21, part2)]
fn part2(input: &str) -> u64 {
    let mut map = GardenMap::from(input.lines());
    let start = map.start;
    map.reachable_count_after(&start, 26501365)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "...........
.....###.#.
.###.##..#.
..#.#...#..
....#.#....
.##..S####.
.##..#...#.
.......##..
.##.#.####.
.##..##.##.
...........";

    #[test]
    fn part1_example() {
        assert_eq!(problem1_impl(EXAMPLE, 6), 16);
    }

    #[rstest]
    #[case(6, 16)]
    #[case(10, 50)]
    #[case(50, 1594)]
    #[case(100, 6536)]
    #[case(500, 167004)]
    fn part2_example(#[case] n: usize, #[case] expect: u64) {
        assert_eq!(problem1_impl(EXAMPLE, n), expect);
    }
}
