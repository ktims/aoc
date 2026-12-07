use std::collections::{HashMap, HashSet, VecDeque};

use aoc_runner_derive::{aoc, aoc_generator};
use grid::{AsCoord2d, Coord2d, Grid};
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
            // println!("{node} -> edge: {dist}");
            return dist;
        }
        q.extend(map[&next].iter().map(|n| (dist + 1, n)))
    }
    unreachable!("couldn't find the edge")
}

fn len_to_node(map: &HashMap<usize, Vec<usize>>, start: usize, finish: usize) -> usize {
    let mut q = VecDeque::new();
    let mut visited: HashSet<usize> = HashSet::new();

    q.push_back((0, &start));
    while let Some((dist, next)) = q.pop_front() {
        if visited.contains(&next) {
            continue;
        }
        visited.insert(*next);
        // nodes on the edge have 3 neighbours
        if *next == finish {
            // println!("{start} -> {finish}: {dist}");
            return dist;
        }
        q.extend(map[&next].iter().map(|n| (dist + 1, n)))
    }
    unreachable!("couldn't find a path {start}->{finish}")
}

fn equal_paths_to_edges(map: &HashMap<usize, Vec<usize>>, node: usize) -> bool {
    if map[&node].len() != 4 {
        return false;
    }
    map[&node].iter().map(|n| len_to_edge(map, *n, node)).all_equal()
}

fn right_turn_offset(ofs: &(i64, i64)) -> (i64, i64) {
    match ofs {
        &(1, 0) => (0, 1),
        &(0, 1) => (-1, 0),
        &(-1, 0) => (0, -1),
        &(0, -1) => (1, 0),
        _ => unreachable!(),
    }
}

fn fill_square(map: &HashMap<usize, Vec<usize>>, grid: &mut Grid<usize>, start: (usize, usize), origin: &Coord2d) {
    let edgelen = map.len().isqrt();
    if edgelen.is_multiple_of(2) || edgelen.pow(2) != map.len() {
        panic!("input map must be a square number with odd square root ({})", map.len())
    }

    if edgelen == 1 {
        grid.set(origin, start.0);
        return;
    }

    // Choose an arbitrary corner as TL and place it at 0,0, then iterate following an arbitrary edge neighbour
    // until we hit another corner, and turn right.
    let mut curpos = origin + &Coord2d { x: 0, y: 0 };
    let mut curid = start.0;
    let mut lastid = start.1;
    let mut direction = (1, 0); // right
    for _ in 0..(edgelen * 4 - 4) {
        grid.set(&curpos, curid);
        (lastid, curid) = map[&curid]
            .iter()
            .map(|id| (curid, *id))
            .find(|(_last, id)| map.contains_key(id) && (map[id].len() == 2 || map[id].len() == 3) && *id != lastid)
            .unwrap();
        curpos = curpos + &direction;
        // next is a corner
        if map[&curid].len() == 2 {
            direction = right_turn_offset(&direction);
        }
    }
}

fn build_grid(map: &mut HashMap<usize, Vec<usize>>) -> Grid<usize> {
    let mut grid = Grid::with_shape(map.len().isqrt(), map.len().isqrt(), 0);
    let mut origin = 0;
    let corners = map
        .iter()
        .filter(|(_n, v)| v.len() == 2 || v.len() == 0)
        .map(|(n, _v)| *n)
        .collect_vec();
    let mut start = (corners[0], 0);
    while map.len() > 1 {
        fill_square(map, &mut grid, start, &Coord2d { x: origin, y: origin });
        let start_corner = *map[grid.get(&(origin + 1, origin)).unwrap()]
            .iter()
            .find(|n| map[n].len() == 4)
            .unwrap();
        let start_exclude = if map.len() == 9 {
            0
        } else {
            *map[grid.get(&(origin, origin + 2)).unwrap()]
                .iter()
                .find(|n| map[n].len() == 4)
                .unwrap()
        };

        start = (start_corner, start_exclude);
        origin += 1;
        map.retain(|k, _v| !grid.data.contains(k));
        map.iter_mut().for_each(|(_k, v)| v.retain(|k| !grid.data.contains(k)));
    }
    grid.set(&(origin, origin), *map.keys().next().unwrap());

    grid
}

#[aoc(day6, part1)]
fn part1(input: &HashMap<usize, Vec<usize>>) -> u64 {
    let centre = input.len().isqrt() as u64 / 2;
    let mut input = input.clone();
    let grid = build_grid(&mut input);
    *grid.get(&(centre, centre)).unwrap() as u64
}

const PART2_START_POS: [Coord2d; 3] = [
    Coord2d { x: 47, y: 30 },
    Coord2d { x: 29, y: 59 },
    Coord2d { x: 56, y: 35 },
];

fn coord_transform(grid: &Grid<usize>, c: Coord2d, n: usize) -> Coord2d {
    let max_x = grid.width() as i64 - 1;
    let max_y = grid.height() as i64 - 1;

    match n {
        0 => Coord2d { x: c.x, y: c.y },
        1 => Coord2d { x: max_x - c.x, y: c.y },
        2 => Coord2d {
            x: max_x - c.x,
            y: max_y - c.y,
        },
        3 => Coord2d { x: c.x, y: max_y - c.y },

        // transposed
        4 => Coord2d { x: c.y, y: c.x },
        5 => Coord2d { x: max_y - c.y, y: c.x },
        6 => Coord2d {
            x: max_y - c.y,
            y: max_x - c.x,
        },
        7 => Coord2d { x: c.y, y: max_x - c.x },

        _ => unreachable!(),
    }
}

fn part2_impl(input: &HashMap<usize, Vec<usize>>, start: &[Coord2d], goal: usize) -> String {
    let mut input = input.clone();
    let grid = build_grid(&mut input);
    let mut offsets;

    for transform in 0..8 {
        offsets = start
            .iter()
            .enumerate()
            .map(|(i, c)| c - coord_transform(&grid, grid.find(&(i + 1)).unwrap(), transform))
            .collect_vec();
        if offsets.iter().all_equal() {
            let goal_pos = coord_transform(&grid, grid.find(&goal).unwrap(), transform) + offsets[0];

            return format!("{},{}", goal_pos.x, goal_pos.y);
        }
    }
    unreachable!()
}

#[aoc(day6, part2)]
fn part2(input: &HashMap<usize, Vec<usize>>) -> String {
    part2_impl(input, &PART2_START_POS, 2026)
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

    const PART2_EXAMPLE_START_POS: [Coord2d; 3] = [
        Coord2d { x: 11, y: 20 },
        Coord2d { x: 10, y: 22 },
        Coord2d { x: 12, y: 20 },
    ];

    #[rstest]
    #[case(EXAMPLE, 6)]
    fn part1_example(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(&parse(input)), expected);
    }

    #[rstest]
    #[case(EXAMPLE, &PART2_EXAMPLE_START_POS, 7, "12,22")]
    fn part2_example(#[case] input: &str, #[case] start: &[Coord2d], #[case] goal: usize, #[case] expected: String) {
        assert_eq!(part2_impl(&parse(input), start, goal).to_string(), expected);
    }
}
