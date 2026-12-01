use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[aoc_generator(day1)]
fn parse(input: &str) -> HashMap<u64, usize> {
    input.lines().map(|l| l.parse::<u64>().unwrap()).counts()
}

#[aoc(day1, part1)]
pub fn part1(input: &HashMap<u64, usize>) -> u64 {
    input
        .iter()
        .sorted_by_key(|(_k, v)| *v)
        .rev()
        .take(3)
        .fold(1, |acc, (k, _v)| acc * k)
}

#[aoc(day1, part2)]
pub fn part2(input: &HashMap<u64, usize>) -> u64 {
    input
        .iter()
        .sorted_by_key(|(_k, v)| *v)
        .take(3)
        .fold(1, |acc, (k, _v)| acc * k)
}

#[cfg(test)]
mod tests {
    use crate::day1::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn problem1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn problem2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
