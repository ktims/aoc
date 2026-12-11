use std::{collections::VecDeque, convert::Infallible, str::FromStr};

use aoc_runner_derive::{aoc, aoc_generator};
use grid::{Coord2d, Grid};

struct Maze {
    grid: Grid<u8>,
    robot_pos: Vec<Coord2d>,
}

impl Maze {
    fn solve_steps_bot(&self, bot: usize) -> u64 {
        let mut q = VecDeque::new();
        q.extend(
            self.grid
                .cardinal_iter(&self.robot_pos[bot])
                .filter(|i| *i.value == b'.' || *i.value == b'S')
                .map(|i| (1u64, self.robot_pos[bot], i.pos)),
        );

        while let Some((steps, prev, next)) = q.pop_front() {
            if *self.grid.get(&next).unwrap() == b'S' {
                return steps;
            }
            q.extend(
                self.grid
                    .cardinal_iter(&next)
                    .filter(|i| i.pos != prev && (*i.value == b'.' || *i.value == b'S'))
                    .map(|i| (steps + 1, next, i.pos)),
            )
        }
        unreachable!("no path found")
    }
    fn solve_steps_all(&self) -> u64 {
        self.robot_pos
            .iter()
            .enumerate()
            .map(|(b, _start)| self.solve_steps_bot(b))
            .sum()
    }
}

impl FromStr for Maze {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid: Grid<u8> = s.as_bytes().into();
        Ok(Self {
            robot_pos: grid.find_all(&b'@').collect(),
            grid,
        })
    }
}

#[aoc_generator(day10)]
fn parse(input: &str) -> Vec<Maze> {
    input.split("\n\n").map(|i| i.parse().unwrap()).collect()
}

#[aoc(day10, part1)]
fn part1(mazes: &Vec<Maze>) -> u64 {
    mazes.iter().fold(1, |acc, m| acc * m.solve_steps_all())
}

#[aoc(day10, part2)]
fn part2(input: &Vec<Maze>) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[rstest]
    #[case(EXAMPLE, 48384)]
    fn part1_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(&parse(EXAMPLE)), expected);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    }
}
