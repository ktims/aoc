use std::collections::{HashMap, HashSet, VecDeque};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[aoc_generator(day6)]
fn parse(input: &str) -> HashMap<usize, Vec<usize>> {
    let connections = input.lines().into_iter().flat_map(|l| {
        let (lhs, rhs) = l.split_once('-').unwrap();
        let origin = lhs.parse::<usize>().unwrap();
        rhs.split(',').map(move |n| (origin, n.parse::<usize>().unwrap()))
    });

    let mut lights: HashMap<usize, Vec<usize>> = HashMap::new();
    for (origin, destination) in connections {
        lights.entry(origin).or_default().push(destination);
        lights.entry(destination).or_default().push(origin);
    }
    lights
}

fn len_to_edge(map: &HashMap<usize, Vec<usize>>, node: usize, from: usize) -> usize {
    let mut q = VecDeque::new();
    let mut visited: HashSet<usize> = HashSet::from_iter(vec![from].into_iter());
    q.extend(map[&node].iter().map(|n| (0, n)));
    while let Some((dist, next)) = q.pop_front() {
        if visited.contains(next) {
            continue;
        }
        visited.insert(*next);
        // nodes on the edge have 3 neighbours
        if map[&next].len() == 3 {
            return dist;
        }
        q.extend(map[&next].iter().map(|n| (dist + 1, n)))
    }
    unreachable!("couldn't find the edge")
}

fn equal_paths_to_edges(map: &HashMap<usize, Vec<usize>>, node: usize) -> bool {
    if map[&node].len() != 4 {
        return false;
    }
    map[&node].iter().map(|n| len_to_edge(map, *n, node)).all_equal()
}

#[aoc(day6, part1)]
fn part1(input: &HashMap<usize, Vec<usize>>) -> u64 {
    *input
        .iter()
        .filter(|(_k, v)| v.len() == 4)
        .map(|(k, _v)| k)
        .find(|n| equal_paths_to_edges(&input, **n))
        .inspect(|mid| println!("{mid}"))
        .unwrap() as u64
}

#[aoc(day6, part2)]
fn part2(input: &HashMap<usize, Vec<usize>>) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[rstest]
    #[case(EXAMPLE, 6)]
    fn part1_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 0)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
