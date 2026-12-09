use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use grid::{AsCoord2d, Coord2d, Grid};
use itertools::Itertools;

#[aoc_generator(day9)]
fn parse(input: &str) -> Grid<u8> {
    input.parse().unwrap()
}

fn is_valid(g: &Grid<u8>, pos: &Coord2d, trace: u8) -> bool {
    let above = g.get(&(pos - &(0, 1)));
    let above_valid = above == Some(&b'|') || above == Some(&b'F') || above == Some(&b'7');
    let below = g.get(&(pos + &(0, 1)));
    let below_valid = below == Some(&b'|') || below == Some(&b'L') || below == Some(&b'J');
    let left = g.get(&(pos - &(1, 0)));
    let left_valid = left == Some(&b'-') || left == Some(&b'F') || left == Some(&b'L');
    let right = g.get(&(pos + &(1, 0)));
    let right_valid = right == Some(&b'-') || right == Some(&b'7') || right == Some(&b'J');

    let valid = match trace {
        b'|' => above_valid && below_valid,
        b'-' => left_valid && right_valid,
        b'F' => right_valid && below_valid,
        b'7' => left_valid && below_valid,
        b'L' => above_valid && right_valid,
        b'J' => above_valid && left_valid,
        _ => unreachable!(),
    };
    valid
}

fn is_valid_relaxed(g: &Grid<u8>, pos: &Coord2d, trace: u8) -> bool {
    let above = g.get(&(pos - &(0, 1)));
    let above_valid = above == Some(&b'.') || above == Some(&b'|') || above == Some(&b'F') || above == Some(&b'7');
    let below = g.get(&(pos + &(0, 1)));
    let below_valid = below == Some(&b'.') || below == Some(&b'|') || below == Some(&b'L') || below == Some(&b'J');
    let left = g.get(&(pos - &(1, 0)));
    let left_valid = left == Some(&b'.') || left == Some(&b'-') || left == Some(&b'F') || left == Some(&b'L');
    let right = g.get(&(pos + &(1, 0)));
    let right_valid = right == Some(&b'.') || right == Some(&b'-') || right == Some(&b'7') || right == Some(&b'J');

    match trace {
        b'|' => above_valid && below_valid,
        b'-' => left_valid && right_valid,
        b'F' => right_valid && below_valid,
        b'7' => left_valid && below_valid,
        b'L' => above_valid && right_valid,
        b'J' => above_valid && left_valid,
        _ => unreachable!(),
    }
}

fn possibilities(g: &Grid<u8>, pos: &Coord2d) -> Vec<u8> {
    const OPTIONS: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];
    let fixed = OPTIONS
        .iter()
        .filter(|trace| is_valid(g, pos, **trace))
        .copied()
        .collect_vec();
    if !fixed.is_empty() {
        return fixed;
    }
    let relaxed = OPTIONS
        .iter()
        .filter(|trace| is_valid_relaxed(g, pos, **trace))
        .copied()
        .collect_vec();
    relaxed
}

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

#[aoc(day9, part1)]
fn part1(g: &Grid<u8>) -> u64 {
    let mut g = g.to_owned();
    let len = g.data.len();
    // let mut impossible = HashSet::new();
    let mut resolved = 0;
    let mut last_resolved = -1;

    while resolved != last_resolved {
        last_resolved = resolved;
        for i in 0..len {
            let c = g.coord(i as i64).unwrap();
            if g.get(&c) != Some(&b'.') {
                // || impossible.contains(&i) {
                continue;
            }
            let poss = possibilities(&g, &c);
            match poss.len() {
                0 => {
                    // impossible.insert(i);
                }
                1 => {
                    resolved += 1;
                    g.set(&c, poss[0]);
                }
                _ => continue,
            };
        }
    }

    score_pcb(&g)
}

#[aoc(day9, part2)]
fn part2(input: &Grid<u8>) -> u64 {
    todo!()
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
    #[case(EXAMPLE, 0)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
