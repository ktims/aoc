use aoc_runner_derive::{aoc, aoc_generator};
use rustc_data_structures::fx::FxHashSet;

use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
    str::FromStr,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Button {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace((u8, u8)),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = std::str::Utf8Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = &s.as_bytes()[1..s.len() - 1];
        match s[0] {
            b'*' => Ok(Self::Mult(s[1] - b'0')),
            b'/' => Ok(Self::Div(s[1] - b'0')),
            b'o' => Ok(Self::Oct),
            b'b' => Ok(Self::Bksp),
            b if s.len() > 1 => Ok(Self::Replace((b - b'0', s[3] - b'0'))),
            b => Ok(Self::Append(b - b'0')),
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append(i) => write!(f, "[{i}]"),
            Self::Mult(i) => write!(f, "[*{i}]"),
            Self::Div(i) => write!(f, "[/{i}]"),
            Self::Replace((a, b)) => write!(f, "[{a}->{b}]"),
            Self::Oct => write!(f, "[oct]"),
            Self::Bksp => write!(f, "[bksp]"),
        }
    }
}

#[derive(Clone, Debug)]
struct Microwave<const DIGITS: u32> {
    displayed: u64,
}

impl<const DIGITS: u32> Microwave<DIGITS> {
    const MAX_N: u64 = 10u64.pow(DIGITS) - 1;
    fn press(&self, button: Button) -> Self {
        let displayed = match button {
            Button::Append(i) => self.displayed * 10 + i as u64,
            Button::Mult(i) => self.displayed * i as u64,
            Button::Div(i) => self.displayed / i as u64,
            Button::Replace((from, to)) => self
                .displayed
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", self.displayed).parse().unwrap(),
            Button::Bksp => self.displayed / 10,
        };
        if Self::MAX_N != 0 && displayed > Self::MAX_N {
            Self {
                displayed: self.displayed,
            }
        } else {
            Self { displayed }
        }
    }
}

#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<Button> {
    input.split_ascii_whitespace().map(|b| b.parse().unwrap()).collect()
}

fn mark_reachable_from(
    reachable: &mut HashMap<u64, usize>,
    state: &Microwave<0>,
    max: usize,
    buttons: &[Button],
    steps: usize,
) {
    if let Some(already_steps) = reachable.get(&state.displayed)
        && steps >= *already_steps
    {
        return;
    }
    reachable.insert(state.displayed, steps);
    if steps == max {
        return;
    }
    for but in buttons {
        mark_reachable_from(reachable, &state.press(*but), max, buttons, steps + 1);
    }
}

#[aoc(day5, part1, DFS)]
fn part1(input: &[Button]) -> u64 {
    let mut reachable = HashMap::new();

    // DFS, mark all reached numbers, if we see something again we have already traversed it and can skip the rest fo the tree
    mark_reachable_from(&mut reachable, &Microwave::<0> { displayed: 0 }, 3, input, 0);
    reachable.keys().sum()
}

#[aoc(day5, part1, BFS)]
fn part1_bfs(input: &[Button]) -> u64 {
    let mut reachable = FxHashSet::default();
    let mut q = VecDeque::new();

    let state = Microwave::<0> { displayed: 0 };
    q.extend(input.iter().map(|b| (state.clone(), 1, b)));

    while let Some((next, steps, button)) = q.pop_front() {
        let new = next.press(*button);
        if reachable.contains(&new.displayed) {
            continue;
        }
        reachable.insert(new.displayed);
        if steps == 3 {
            continue;
        }
        q.extend(input.iter().map(|b| (new.clone(), steps + 1, b)));
    }

    reachable.iter().sum()
}

#[aoc(day5, part2)]
fn part2(input: &[Button]) -> u64 {
    let mut reachable = FxHashSet::default();
    let mut q = VecDeque::new();

    let state = Microwave::<4> { displayed: 0 };
    q.extend(input.iter().map(|b| (state.clone(), b)));

    while let Some((next, button)) = q.pop_front() {
        let new = next.press(*button);
        if reachable.contains(&new.displayed) {
            continue;
        }
        reachable.insert(new.displayed);
        q.extend(input.iter().map(|b| (new.clone(), b)));
    }

    reachable.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[rstest]
    #[case(EXAMPLE, 4268)]
    fn part1_example(
        #[case] input: &str,
        #[case] expected: u64,
        #[values(part1, part1_bfs)] version: fn(&[Button]) -> u64,
    ) {
        assert_eq!(version(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 35332647)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
