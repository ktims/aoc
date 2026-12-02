use nom::{
    bytes::complete::tag,
    character::complete::digit1,
    combinator::map_res,
    multi::{many1, separated_list1},
    AsBytes, IResult, Input, Parser,
};
use regex::Regex;
use std::{io::Read, time::Instant};

#[derive(Clone, Debug)]
struct Package {
    l: u64,
    w: u64,
    h: u64,
}

impl<'a, T> From<T> for Package
where
    T: Iterator<Item = &'a str>,
{
    fn from(mut value: T) -> Self {
        Package {
            l: value.next().unwrap().parse().unwrap(),
            w: value.next().unwrap().parse().unwrap(),
            h: value.next().unwrap().parse().unwrap(),
        }
    }
}

impl Package {
    fn from_arr(value: [u64; 3]) -> Self {
        Package {
            l: value[0],
            w: value[1],
            h: value[2],
        }
    }
    fn paper_required(&self) -> u64 {
        let sides = [self.l * self.w, self.w * self.h, self.h * self.l];
        let shortest = sides.iter().min().unwrap();

        sides.iter().sum::<u64>() * 2 + shortest
    }
    fn ribbon_required(&self) -> u64 {
        let faces = [
            2 * (self.l + self.w),
            2 * (self.w + self.h),
            2 * (self.h + self.l),
        ];
        let shortest = faces.iter().min().unwrap();
        let volume = self.l * self.w * self.h;

        *shortest + volume
    }
}

fn parse_machine(input: &str) -> Vec<Package> {
    let start = Instant::now();
    let mut out = Vec::with_capacity(1000);

    let mut dim = [0u64; 3];
    let mut pos = 0usize;
    for c in input.chars() {
        match c {
            'x' => pos += 1,
            '\n' => {
                out.push(Package::from_arr(dim));
                dim = [0u64; 3];
                pos = 0
            }
            _ => dim[pos] = dim[pos] * 10 + c.to_digit(10).unwrap() as u64,
        }
    }
    let total = Instant::now() - start;

    println!("Machine: parse: {:?} parsed: {}", total, out.len());
    out
}

fn parse_split(input: &str) -> Vec<Package> {
    let start = Instant::now();
    let out: Vec<Package> = input
        .lines()
        .map(|line| {
            let split = line.split('x');
            split.into()
        })
        .collect();
    let total = Instant::now() - start;

    println!("Split: parse: {:?} parsed: {}", total, out.len());
    out
}

fn parse_regex(input: &str) -> Vec<Package> {
    let start = Instant::now();
    let re = Regex::new(r"(?m)^(\d+)x(\d+)x(\d+)$").unwrap();
    let re_compile = Instant::now() - start;

    let out: Vec<Package> = re
        .captures_iter(input)
        .map(|caps| caps.iter().skip(1).map(|m| m.unwrap().as_str()).into())
        .collect();
    let total = Instant::now() - start;

    println!(
        "RE: compile: {:?} parse: {:?} parsed: {}",
        re_compile,
        total,
        out.len()
    );

    out
}

fn take_number(input: &str) -> IResult<&str, u64> {
    map_res(digit1, |s: &str| s.parse::<u64>()).parse(input)
}

fn parse_dims(input: &str) -> IResult<&str, Package> {
    let (input, l) = take_number(input)?;
    let (input, _) = tag("x")(input)?;
    let (input, w) = take_number(input)?;
    let (input, _) = tag("x")(input)?;
    let (input, h) = take_number(input)?;
    Ok((input, Package { l, w, h }))
}

fn parse_nom(input: &str) -> Vec<Package> {
    let start = Instant::now();
    let out = separated_list1(tag("\n"), parse_dims)
        .parse(input)
        .unwrap()
        .1;
    let total = Instant::now() - start;
    println!("nom: parse: {:?} parsed: {}", total, out.len());
    out
}

fn part1(packages: &Vec<Package>) -> u64 {
    packages.iter().fold(0, |a, p| a + p.paper_required())
}

fn part2(packages: &Vec<Package>) -> u64 {
    packages.iter().fold(0, |a, p| a + p.ribbon_required())
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    let n = parse_dims("123x123x123").unwrap();
    println!("{:?}", n);

    let packages = parse_regex(&input);
    println!("regex part 1: {}", part1(&packages));
    println!("regex part 2: {}", part2(&packages));

    let packages = parse_split(&input);
    println!("split part 1: {}", part1(&packages));
    println!("split part 2: {}", part2(&packages));

    let packages = parse_machine(&input);
    println!("machine part 1: {}", part1(&packages));
    println!("machine part 2: {}", part2(&packages));

    let packages = parse_nom(&input);
    println!("nom part 1: {}", part1(&packages));
    println!("nom part 2: {}", part2(&packages));

    let start = Instant::now();
    let p1 = part1(&packages);
    let p1_d = Instant::now() - start;

    let start = Instant::now();
    let p2 = part2(&packages);
    let p2_d = Instant::now() - start;

    println!("part1 solution: {p1} ({p1_d:?}) part 2 solution: {p2} ({p2_d:?})");
}
