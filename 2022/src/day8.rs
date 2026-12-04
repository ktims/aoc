use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::str::FromStr;

use grid::{Coord2d, Grid};

#[aoc_generator(day8)]
fn parse(input: &str) -> Grid<u8> {
    Grid::from_str(input).unwrap()
}

#[aoc(day8, part1)]
fn part1(input: &Grid<u8>) -> u64 {
    let mut visible_map = input.same_shape(false);
    for y in 0..input.height() {
        let mut left_max = 0u8;
        let mut right_max = 0u8;
        for x in 0..input.width() {
            let height_left = *input.get(&(x as i64, y as i64)).unwrap();
            if height_left > left_max {
                left_max = height_left;
                visible_map.set(&(x as i64, y as i64), true);
            }
            let height_right = *input.get(&(input.width() as i64 - 1 - x as i64, y as i64)).unwrap();
            if height_right > right_max {
                right_max = height_right;
                visible_map.set(&(input.width() as i64 - 1 - x as i64, y as i64), true);
            }
        }
    }
    for x in 0..input.width() {
        let mut top_max = 0u8;
        let mut bottom_max = 0u8;
        for y in 0..input.height() {
            let height_top = *input.get(&(x as i64, y as i64)).unwrap();
            if height_top > top_max {
                top_max = height_top;
                visible_map.set(&(x as i64, y as i64), true);
            }
            let height_bottom = *input.get(&(x as i64, input.height() as i64 - 1 - y as i64)).unwrap();
            if height_bottom > bottom_max {
                bottom_max = height_bottom;
                visible_map.set(&(x as i64, input.height() as i64 - 1 - y as i64), true);
            }
        }
    }

    visible_map.count(&true) as u64
}

#[aoc(day8, part2)]
fn part2(input: &Grid<u8>) -> u64 {
    let mut scenic_scores = input.same_shape(0usize);
    for tree in input.coord_iter() {
        let height = input.get(&tree);
        let left_score = (1..=tree.x)
            .take_while_inclusive(|x_ofs| input.get(&(tree.x - x_ofs, tree.y)) < height)
            .count();
        let right_score = (1..(input.width() as i64 - tree.x))
            .take_while_inclusive(|x_ofs| input.get(&(tree.x + x_ofs, tree.y)) < height)
            .count();
        let up_score = (1..=tree.y)
            .take_while_inclusive(|y_ofs| input.get(&(tree.x, tree.y - y_ofs)) < height)
            .count();
        let down_score = (1..(input.height() as i64 - tree.y))
            .take_while_inclusive(|y_ofs| input.get(&(tree.x, tree.y + y_ofs)) < height)
            .count();
        scenic_scores.set(&tree, left_score * right_score * up_score * down_score);
    }

    *scenic_scores.item_iter().map(|i| i.value).max().unwrap() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "30373
25512
65332
33549
35390";

    #[rstest]
    #[case(EXAMPLE, 21)]
    fn part1_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 8)]
    fn part2_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(&parse(input)), expected);
    }
}
