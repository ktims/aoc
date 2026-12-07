use std::collections::{HashMap, VecDeque};

use aoc_runner_derive::{aoc, aoc_generator};
use grid::{AsCoord2d, Coord2d};
use itertools::Itertools;
use regex::regex;

use crate::day7::Instruction::Exact;

enum Instruction {
    Exact(i64, i64),
    Offset(String, (i64, i64)),
    Between(String, String),
}

impl Instruction {
    fn deps(&self) -> Vec<&str> {
        match self {
            Self::Exact(_, _) => vec![],
            Self::Offset(a, _) => vec![a],
            Self::Between(a, b) => vec![a, b],
        }
    }
}

fn parse_instruction(line: &str) -> (String, Instruction) {
    let re_exact = regex!(r"([A-Z]+) is at ([0-9]+),([0-9]+)");
    let re_offset = regex!(r"([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)");
    let re_between = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)");

    match line {
        _ if let Some(m) = re_exact.captures(line) => (
            m.get(1).unwrap().as_str().to_owned(),
            Instruction::Exact(
                m.get(2).unwrap().as_str().parse().unwrap(),
                m.get(3).unwrap().as_str().parse().unwrap(),
            ),
        ),
        _ if let Some(m) = re_offset.captures(line) => (
            m.get(1).unwrap().as_str().to_owned(),
            Instruction::Offset(
                m.get(4).unwrap().as_str().to_owned(),
                (
                    m.get(2).unwrap().as_str().parse().unwrap(),
                    m.get(3).unwrap().as_str().parse().unwrap(),
                ),
            ),
        ),
        _ if let Some(m) = re_between.captures(line) => (
            m.get(1).unwrap().as_str().to_owned(),
            Instruction::Between(
                m.get(2).unwrap().as_str().to_owned(),
                m.get(3).unwrap().as_str().to_owned(),
            ),
        ),

        _ => unreachable!(),
    }
}

#[aoc_generator(day7)]
fn parse(input: &str) -> HashMap<String, Instruction> {
    let mut locations = HashMap::new();
    for inst in input.lines() {
        let inst = parse_instruction(inst);
        locations.insert(inst.0, inst.1);
    }
    locations
}

#[aoc(day7, part1)]
fn part1(instructions: &HashMap<String, Instruction>) -> String {
    let mut q = VecDeque::new();
    let mut locations = HashMap::new();
    q.push_back("SHOVEL");
    while let Some(next) = q.pop_front() {
        let deps = instructions[next].deps();
        let unresolved = deps.into_iter().filter(|k| !locations.contains_key(*k)).collect_vec();
        let unresolved_count = unresolved.len();
        q.extend(unresolved);
        if unresolved_count > 0 {
            q.push_back(next);
        } else {
            locations.insert(
                next.to_owned(),
                match &instructions[next] {
                    Instruction::Exact(x, y) => Coord2d { x: *x, y: *y },
                    Instruction::Offset(k, ofs) => {
                        let pos: Coord2d = locations[k];
                        pos + ofs
                    }
                    Instruction::Between(a, b) => {
                        let pos = (locations[a], locations[b]);
                        Coord2d {
                            x: (pos.0.x + pos.1.x) / 2,
                            y: (pos.0.y + pos.1.y) / 2,
                        }
                    }
                },
            );
        }
    }
    format!("{},{}", locations["SHOVEL"].x, locations["SHOVEL"].y)
}

#[aoc(day7, part2)]
fn part2(input: &HashMap<String, Instruction>) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[rstest]
    #[case(EXAMPLE, "10185,13797")]
    fn part1_example(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, "")]
    fn part2_example(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
