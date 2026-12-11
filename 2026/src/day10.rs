use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    convert::Infallible,
    str::FromStr,
};

use aoc_runner_derive::{aoc, aoc_generator};
use grid::{AsCoord2d, Coord2d, Grid};

struct Maze {
    grid: Grid<u8>,
    robot_pos: Vec<Coord2d>,
    shelter_pos: Vec<Coord2d>,
}

#[derive(Eq, Debug)]
struct State {
    max_dist: u64,
    steps: u64,
    dir: (i64, i64),
    bots: Vec<Coord2d>,
}

impl Ord for State {
    // reversed
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (other.max_dist + other.steps).cmp(&(self.max_dist + self.steps))
    }
}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}
impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        (self.max_dist + self.steps) == (other.max_dist + other.steps)
    }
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

    const DIRECTIONS: [(i64, i64); 4] = [
        (-1, 0), // left
        (1, 0),  // right
        (0, -1), // up
        (0, 1),  // down
    ];

    fn move_bot(&self, bots: &Vec<Coord2d>, bot: usize, ofs: &(i64, i64)) -> Option<Coord2d> {
        let pos = bots[bot] + ofs;
        match self.grid.get(&pos) {
            Some(&b'@' | &b'.' | &b'S') => Some(pos),

            _ => None,
        }
    }
    fn move_bots(&self, bots: &mut Vec<Coord2d>, ofs: &(i64, i64)) -> bool {
        let mut moved = false;
        for bot in 0..bots.len() {
            if let Some(new_pos) = self.move_bot(bots, bot, ofs) {
                moved = true;
                bots[bot] = new_pos
            }
        }
        moved
    }
    fn closest_shelter_dist(&self, pos: &Coord2d) -> u64 {
        self.shelter_pos.iter().map(|s| s.manhattan(pos)).min().unwrap()
    }
    fn broadcast_steps(&self) -> u64 {
        let mut q = BinaryHeap::new();
        let mut best_to_state: HashMap<Vec<Coord2d>, u64> = HashMap::new();
        best_to_state.insert(self.robot_pos.clone(), 0);
        q.extend(Self::DIRECTIONS.map(|dir| {
            let mut bots = self.robot_pos.clone();
            self.move_bots(&mut bots, &dir);
            State {
                max_dist: bots.iter().map(|bot| self.closest_shelter_dist(bot)).max().unwrap(),
                steps: 1,
                dir,
                bots,
            }
        }));

        while let Some(state) = q.pop() {
            if state.bots.iter().all(|pos| self.grid.get(pos) == Some(&b'S')) {
                return state.steps;
            }
            if let Some(best_steps) = best_to_state.get(&state.bots)
                && state.steps >= *best_steps
            {
                continue;
            } else {
                best_to_state.insert(state.bots.clone(), state.steps);
            }
            q.extend(Self::DIRECTIONS.into_iter().filter_map(|dir| {
                let mut bots = state.bots.clone();
                if self.move_bots(&mut bots, &dir) {
                    Some(State {
                        max_dist: bots.iter().map(|bot| self.closest_shelter_dist(bot)).max().unwrap(),
                        steps: state.steps + 1,
                        dir,
                        bots,
                    })
                } else {
                    None
                }
            }));
        }
        unreachable!("no path found")
    }
}

impl FromStr for Maze {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid: Grid<u8> = s.as_bytes().into();
        Ok(Self {
            robot_pos: grid.find_all(&b'@').collect(),
            shelter_pos: grid.find_all(&b'S').collect(),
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
fn part2(mazes: &Vec<Maze>) -> u64 {
    mazes.iter().fold(1, |acc, m| acc * m.broadcast_steps())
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
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 21*16*34)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
