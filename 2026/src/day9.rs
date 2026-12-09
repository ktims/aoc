use std::{collections::BinaryHeap, fmt::Display};

use aoc_runner_derive::{aoc, aoc_generator};
use grid::{AsCoord2d, Coord2d, Grid};
use itertools::Itertools;

#[aoc_generator(day9)]
fn parse(input: &str) -> Grid<u8> {
    input.parse().unwrap()
}

const OPTIONS: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];

fn score(c: u8) -> u64 {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        b'.' | b'#' => 0,
        _ => unreachable!(),
    }
}

fn score_pcb(g: &Grid<u8>) -> u64 {
    g.data.iter().enumerate().fold(0, |acc, (i, c)| {
        let xy = g.coord(i as i64).unwrap();
        acc + score(*c) * (1 + xy.y as u64 + 1000 * xy.x as u64)
    })
}

fn repair_trace(g: &mut Grid<u8>, pos: &Coord2d) {
    let poss = possibilities(g, pos);
    if poss.len() != 1 {
        return;
    }
    g.set(pos, poss[0]);
    let neighs = g
        .cardinal_iter(pos)
        .filter(|i| *i.value == b'.')
        .map(|i| i.pos)
        .collect_vec();
    for neigh in neighs {
        repair_trace(g, &neigh);
    }
}

fn repair_damage(g: &mut Grid<u8>) {
    let len = g.data.len();

    for i in 0..len {
        let pos = g.coord(i as i64).unwrap();
        if let Some(c) = g.get(&pos)
            && *c == b'.'
        {
            repair_trace(g, &pos);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn pos_forward(&self, c: &Coord2d) -> Coord2d {
        c + self.ofs()
    }
    fn pos_back(&self, c: &Coord2d) -> Coord2d {
        c + self.inv().ofs()
    }
    fn ofs(&self) -> Coord2d {
        match self {
            Self::Left => (-1, 0).to_coord(),
            Self::Right => (1, 0).to_coord(),
            Self::Up => (0, -1).to_coord(),
            Self::Down => (0, 1).to_coord(),
        }
    }
    fn inv(&self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }
    fn valid(trace: u8) -> (Self, Self) {
        match trace {
            b'-' => (Self::Left, Self::Right),
            b'|' => (Self::Up, Self::Down),
            b'F' => (Self::Right, Self::Down),
            b'7' => (Self::Left, Self::Down),
            b'L' => (Self::Right, Self::Up),
            b'J' => (Self::Left, Self::Up),
            _ => unreachable!("invalid trace {}", trace as char),
        }
    }
    fn next(&self, trace: u8) -> Option<Self> {
        let inv = self.inv();
        let valid = Self::valid(trace);
        if valid.0 == inv {
            Some(valid.1)
        } else if valid.1 == inv {
            Some(valid.0)
        } else {
            None
        }
    }
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Left => "left",
                Self::Right => "right",
                Self::Up => "up",
                Self::Down => "down",
            }
        )
    }
}

// if we place c at pos, is it a valid placement with respect
// to existing traces? checks that both ends of c land in bounds
// and that all cardinal neighbours have a compatible boundary.
fn compatible(g: &Grid<u8>, pos: &Coord2d, c: u8) -> bool {
    let (a, b) = Direction::valid(c);
    let ends = [a.pos_forward(&pos), b.pos_forward(&pos)];
    ends.iter().all(|end| g.is_valid(end))
        && g.cardinal_iter(pos).all(|n| {
            let opens_here = ends.contains(&n.pos);
            match *n.value {
                b'.' => true,
                b'#' => !opens_here,
                trace => {
                    let (a, b) = Direction::valid(trace);
                    let opens_there = a.pos_forward(&n.pos) == *pos || b.pos_forward(&n.pos) == *pos;
                    opens_here == opens_there
                }
            }
        })
}

// compatible traces at position
fn possibilities(g: &Grid<u8>, pos: &Coord2d) -> Vec<u8> {
    OPTIONS
        .into_iter()
        .filter(|trace| compatible(g, &pos, *trace))
        .collect()
}

fn loop_length(g: &Grid<u8>, start: Coord2d) -> usize {
    let trace_at = |pos: &Coord2d| g.get(pos).copied().filter(|tile| OPTIONS.contains(tile));

    let Some(tile) = trace_at(&start) else {
        return 0;
    };
    let (first, _) = Direction::valid(tile);
    let mut dir = first;
    let mut pos = dir.pos_forward(&start);

    for length in 1..=g.data.len() {
        let Some(next) = trace_at(&pos).and_then(|tile| dir.next(tile)) else {
            return 0;
        };

        if pos == start {
            return if next == first { length } else { 0 };
        }

        dir = next;
        pos = dir.pos_forward(&pos);
    }

    0
}

fn least_possibilities(g: &Grid<u8>) -> Option<(Coord2d, Vec<u8>)> {
    let mut best: Option<(Coord2d, Vec<u8>)> = None;

    for i in g.item_iter().filter(|i| *i.value == b'.') {
        let poss = possibilities(g, &i.pos);
        // not done and not possible
        if poss.len() == 0 {
            return None;
        }
        // 1 will always be the minimum so return early
        if poss.len() == 1 {
            return Some((i.pos, poss));
        }
        // otherwise find the best
        if best.as_ref().is_none_or(|(_, best_poss)| poss.len() < best_poss.len()) {
            best.replace((i.pos, poss));
        }
    }

    best
}

fn close_loop(initial: &Grid<u8>) -> Grid<u8> {
    let start = initial
        .coord_iter()
        .find(|pos| initial.get(pos) != Some(&b'#'))
        .unwrap();
    let target_len = initial.data.iter().filter(|&&tile| tile != b'#').count();

    let mut stack = vec![initial.clone()];

    // DFS at branches
    while let Some(mut g) = stack.pop() {
        // find the trace with the fewest possibilities. if there is a cell with no possibilities, we can
        // discard this branch. if there is a cell with 1 possibility, we can fix it and continue with the next-least.
        // otherwise push the options into the DFS and resume the search
        while let Some((pos, bilities)) = least_possibilities(&g) {
            if bilities.len() == 1 {
                g.set(&pos, bilities[0]);
                let len = loop_length(&g, pos);
                // need to make sure our placement doesn't generate any short loops, which is not a valid solution
                if !(len == 0 || len == target_len) {
                    break;
                }
            } else {
                for poss in bilities {
                    let mut g = g.clone();
                    g.set(&pos, poss);
                    let len = loop_length(&g, pos);
                    if len == 0 || len == target_len {
                        stack.push(g);
                    }
                }
                break;
            }
        }
        if loop_length(&g, start) == target_len {
            return g;
        }
    }

    unreachable!("no solution found")
}

#[aoc(day9, part1)]
fn part1(g: &Grid<u8>) -> u64 {
    let mut g = g.to_owned();
    repair_damage(&mut g);
    score_pcb(&g)
}

#[aoc(day9, part2)]
fn part2(g: &Grid<u8>) -> u64 {
    let mut g = g.to_owned();
    repair_damage(&mut g);
    g = close_loop(&mut g);

    score_pcb(&g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE2: &str = "F-7
|#|
L-J";

    const EXAMPLE3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[rstest]
    #[case(EXAMPLE, 290521)]
    #[case(EXAMPLE2, 50104)]
    #[case(EXAMPLE3, 1853455)]
    fn part1_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 662985)]
    #[case(EXAMPLE3, 2663193)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
