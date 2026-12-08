use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

struct PassPasswordWordGen {
    seed: String,
    start: usize,
    length: usize,
}

#[aoc_generator(day8)]
fn parse(input: &str) -> PassPasswordWordGen {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_once(": ").unwrap().1.to_owned();
    let start = lines
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();
    PassPasswordWordGen { seed, start, length }
}

#[aoc(day8, part1)]
fn part1(input: &PassPasswordWordGen) -> String {
    let expected_length = input.start + input.length;
    let mut password = Vec::with_capacity(expected_length);
    password.extend_from_slice(input.seed.as_bytes());

    let mut n = 1;
    while password.len() < expected_length {
        let adding = password[n - 1..n - 1 + n].iter().rev().copied().collect_vec();
        password.extend_from_slice(adding.as_slice());
        n += 1;
    }
    String::from_utf8_lossy(&password[input.start - 1..input.start + input.length - 1]).to_string()
}

#[aoc(day8, part2)]
fn part2(input: &PassPasswordWordGen) -> String {
    "".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[rstest]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "dceacbed");
    }

    #[rstest]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "edebcaac");
    }
}
