use std::{convert::Infallible, str::FromStr};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Copy, Clone, Debug)]
enum Instruction {
    Add(i64),
    Sub(i64),
}

impl FromStr for Instruction {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens = s.split_whitespace().collect_vec();
        Ok(if tokens[2] == "acc" {
            Self::Add(tokens[4].parse().unwrap())
        } else {
            Self::Sub(tokens[2].parse().unwrap())
        })
    }
}

impl Instruction {
    fn exec(&self, acc: i64) -> i64 {
        match self {
            Self::Add(n) => acc + *n,
            Self::Sub(n) => *n - acc,
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Predicate {
    Always,
    Lt(i64),
    Gt(i64),
}

impl FromStr for Predicate {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // acc < 460
        // acc > 460
        let b = s.as_bytes();
        let val = s.split_at(6).1.parse().unwrap();
        Ok(match b[4] {
            b'<' => Self::Lt(val),
            b'>' => Self::Gt(val),
            _ => unreachable!("invalid predicate"),
        })
    }
}

impl Predicate {
    fn check(&self, acc: i64) -> bool {
        match self {
            Self::Always => true,
            Self::Gt(n) => acc > *n,
            Self::Lt(n) => acc < *n,
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct ConditionalInstruction {
    inst: Instruction,
    pred: Predicate,
}

impl FromStr for ConditionalInstruction {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((inst, pred)) = s.split_once(" if ") {
            Ok(Self {
                inst: inst.parse().unwrap(),
                pred: pred.parse().unwrap(),
            })
        } else {
            Ok(Self {
                inst: s.parse().unwrap(),
                pred: Predicate::Always,
            })
        }
    }
}

impl ConditionalInstruction {
    fn exec(&self, acc: i64) -> i64 {
        if self.pred.check(acc) { self.inst.exec(acc) } else { acc }
    }
}

#[derive(Clone, Debug)]
struct Machine {
    program: Vec<ConditionalInstruction>,
    // pc: usize,
    acc: i64,
}

impl FromStr for Machine {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let program = s.lines().map(|l| l.parse().unwrap()).collect();

        Ok(Self {
            program,
            // pc: 0,
            acc: 2026,
        })
    }
}

impl Machine {
    fn run(&mut self) -> i64 {
        for inst in &self.program {
            self.acc = inst.exec(self.acc)
        }
        self.acc
    }
}

#[aoc_generator(day11)]
fn parse(input: &str) -> Machine {
    input.parse().unwrap()
}

#[aoc(day11, part1)]
fn part1(m: &Machine) -> i64 {
    let mut m = m.to_owned();
    m.run()
}

#[aoc(day11, part2)]
fn part2(input: &Machine) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[rstest]
    #[case(EXAMPLE, 3545)]
    fn part1_example(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    }
}
