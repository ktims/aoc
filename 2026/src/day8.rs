use aoc_runner_derive::{aoc, aoc_generator};
use indicatif::ProgressBar;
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
    let expected_length = input.start + input.length - 1;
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

fn n_for_length(length: usize) -> i64 {
    // final length will be sum of integers 1 to n = n(n+1)
    //  so target n >= start + length
    (-1 + (1 + 8 * length).isqrt() as i64) / 2 + 1
}

fn tot_length_for_n(n: usize) -> usize {
    (n * n + n) / 2
}

fn part2_impl(input: &PassPasswordWordGen, start_offset: usize) -> String {
    let start = input.start + start_offset;
    // n will be >> length so we don't need to consider more than 2 generations
    let n_start = n_for_length(start - 1 - input.seed.len()) as usize;
    let n_end = n_for_length(start - 1 - input.seed.len() + input.length) as usize;

    let start_range = tot_length_for_n(n_start - 1) + input.seed.len()..tot_length_for_n(n_start) + input.seed.len();
    let end_range = tot_length_for_n(n_end - 1) + input.seed.len()..tot_length_for_n(n_end) + input.seed.len();
    let min_length = 2 * n_end; //need to build to the _end_ of generation n_end's source material

    let mut password = Vec::from_iter(input.seed.as_bytes().iter().copied());

    let mut n = 0;
    while password.len() < min_length {
        n += 1;
        let adding = password[n - 1..n - 1 + n].iter().rev().copied().collect_vec();
        password.extend_from_slice(adding.as_slice());
    }

    let mut final_pass = String::new();
    for i in start - 1..start + input.length - 1 {
        if start_range.contains(&i) {
            let pass_ofs = n_start - 2 + (start_range.len() - (i - start_range.start));
            final_pass.push(password[pass_ofs] as char)
        } else if end_range.contains(&i) {
            let pass_ofs = n_end - 2 + (end_range.len() - (i - end_range.start));
            final_pass.push(password[pass_ofs] as char)
        }
    }
    final_pass
}

#[aoc(day8, part2)]
fn part2(input: &PassPasswordWordGen) -> String {
    part2_impl(input, 100000000000000)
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
    #[case(EXAMPLE, 0, "dceacbed")]
    #[case(EXAMPLE, 100000000000000, "edebcaac")]
    fn part2_example(#[case] input: &str, #[case] start_offset: usize, #[case] expected: &str) {
        assert_eq!(part2_impl(&parse(input), start_offset), expected);
    }
}
