use std::{
    collections::{HashMap, VecDeque},
    iter::once,
};

use aoc_runner_derive::{aoc, aoc_generator};
use grid::Coord2d;
use itertools::Itertools;
use linalg::Matrix;
use num::Complex;
use regex::regex;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Instruction {
    Exact(i64, i64),
    Offset(String, (i64, i64)), // Can hold Inverse as well with the same semantics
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

#[aoc_generator(day7, part1, Dumb)]
fn parse(input: &str) -> HashMap<String, Instruction> {
    let mut locations = HashMap::new();
    for inst in input.lines() {
        let inst = parse_instruction(inst);
        locations.insert(inst.0, inst.1);
    }
    locations
}
#[aoc_generator(day7)]
fn parse2(input: &str) -> Vec<(String, Instruction)> {
    input.lines().map(parse_instruction).collect()
}

fn find_item(instructions: &HashMap<String, Instruction>, target: &str) -> Coord2d {
    let mut q = VecDeque::new();
    let mut locations = HashMap::new();
    q.push_back(target);
    while let Some(next) = q.pop_front() {
        let deps = instructions[next].deps();
        let unresolved = deps.into_iter().filter(|k| !locations.contains_key(*k)).collect_vec();
        let unresolved_count = unresolved.len();
        for k in unresolved {
            q.push_front(k);
        }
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
    locations[target]
}

#[aoc(day7, part1, Dumb)]
fn part1(instructions: &HashMap<String, Instruction>) -> String {
    let location = find_item(instructions, "SHOVEL");
    format!("{},{}", location.x, location.y)
}

#[aoc(day7, part1, Linalg)]
fn part1_linalg(instructions: &[(String, Instruction)]) -> String {
    part2_impl(instructions, "SHOVEL")
}

#[aoc(day7, part2)]
fn part2(instructions: &[(String, Instruction)]) -> String {
    part2_impl(instructions, "X")
}
fn part2_impl(instructions: &[(String, Instruction)], target: &str) -> String {
    let variables: HashMap<&str, usize> = instructions
        .iter()
        .flat_map(|(var, inst)| inst.deps().into_iter().chain(once(var.as_str())))
        .unique()
        .enumerate()
        .map(|(i, v)| (v, i))
        .collect();

    let mut mat: Matrix<Complex<f64>> = Matrix::new(instructions.len(), variables.len() + 1);
    let result_col = variables.len();
    for (row, (target, inst)) in instructions.iter().enumerate() {
        match inst {
            Instruction::Exact(x, y) => {
                mat.set(row, variables[target.as_str()], Complex { re: 1., im: 0. });
                mat.set(
                    row,
                    result_col,
                    Complex {
                        re: *x as f64,
                        im: *y as f64,
                    },
                )
            }
            Instruction::Offset(rel_to, (x_ofs, y_ofs)) => {
                mat.set(row, variables[target.as_str()], Complex { re: 1., im: 0. });
                mat.set(row, variables[rel_to.as_str()], Complex { re: -1., im: 0. });
                mat.set(
                    row,
                    result_col,
                    Complex {
                        re: *x_ofs as f64,
                        im: *y_ofs as f64,
                    },
                )
            }
            Instruction::Between(a, b) => {
                mat.set(row, variables[target.as_str()], Complex { re: -2., im: 0. });
                mat.set(row, variables[a.as_str()], Complex { re: 1., im: 0. });
                mat.set(row, variables[b.as_str()], Complex { re: 1., im: 0. })
            }
        }
    }
    let results = mat.gaussian_elimination();
    let result = results[variables[target]].unwrap();
    format!("{},{}", result.re, result.im)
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
    #[case(EXAMPLE, "10185,13797")]
    fn part1_example_linalg(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part1_linalg(&parse2(input)), expected)
    }
    #[rstest]
    #[case(EXAMPLE, "10185,13797")]
    fn part2_example(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part2_impl(&parse2(input), "SHOVEL"), expected);
    }
}
