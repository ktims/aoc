use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day8)]
fn parse(input: &str) -> String {
    todo!()
}

#[aoc(day8, part1)]
fn part1(input: &str) -> u64 {
    0
}

#[aoc(day8, part2)]
fn part2(input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 0);
    }
}
