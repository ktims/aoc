use std::collections::VecDeque;

use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|l| l.as_bytes().to_owned()).collect()
}

const OPTIONS: &[u8] = b"roygbv";

fn test_instructions(barcode: &[u8], instructions: &[u8]) -> bool {
    instructions
        .iter()
        .cycle()
        .zip(barcode.iter())
        .all(|(inst, code)| *code == b'?' || code == inst)
}

fn possible_insts(code: u8) -> Vec<u8> {
    if code == b'?' { OPTIONS.to_owned() } else { vec![code] }
}

fn shortest_sequence(barcode: &[u8]) -> Vec<u8> {
    // use bfs to find the lowest cost matching instruction set
    //
    // nodes - instruction sequences, edges cost 1, return on finding a sequence
    // where test_instructions passes

    let mut q = VecDeque::new();
    q.extend(possible_insts(barcode[0]).into_iter().map(|c| (1, vec![c])));

    while let Some((cost, next)) = q.pop_front() {
        if test_instructions(barcode, &next) {
            return next;
        }
        q.extend(possible_insts(barcode[next.len()]).into_iter().map(|c| {
            let mut new = next.clone();
            new.push(c);
            (cost + 1, new)
        }))
    }

    unreachable!("no solution found")
}

#[aoc(day4, part1)]
fn part1(input: &Vec<Vec<u8>>) -> u64 {
    input
        .iter()
        .map(|barcode| shortest_sequence(barcode).len())
        .sum::<usize>() as u64
}

#[aoc(day4, part2)]
fn part2(input: &Vec<Vec<u8>>) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    #[rstest]
    #[case(b"rgbrgbrgbr", b"rgb")]
    #[case(b"?rv", b"vr")]
    #[case(b"o??v???y", b"ovyvo")]
    fn inst_check(#[case] barcode: &[u8], #[case] instructions: &[u8]) {
        assert!(test_instructions(barcode, instructions))
    }

    #[rstest]
    #[case(EXAMPLE, 16)]
    fn part1_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 0)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
