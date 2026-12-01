use std::{
    collections::{HashMap, HashSet},
    fs::File,
};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Debug)]
enum DirEntry {
    Directory,
    File(u64),
}

type Filesystem = HashMap<String, HashMap<String, DirEntry>>;

fn new_cwd(old_cwd: &str, target: &str) -> String {
    match target {
        "/" => "/".to_owned(),
        ".." => {
            let mut tokens = old_cwd.split('/').collect_vec();
            tokens.pop();
            tokens.pop();
            tokens.join("/") + "/"
        }
        s => old_cwd.to_owned() + s + "/",
    }
}

fn dir_usage(fs: &Filesystem, path: &str) -> u64 {
    fs.iter()
        .filter(|(k, _v)| k.starts_with(path))
        .map(|(_k, v)| {
            v.values()
                .map(|v| match v {
                    DirEntry::File(n) => *n,
                    _ => 0,
                })
                .sum::<u64>()
        })
        .sum()
}

#[aoc_generator(day7)]
fn parse(input: &str) -> Filesystem {
    let mut cwd = "/".to_owned();
    let mut fs = Filesystem::new();
    let mut lines = input.lines();

    while let Some(line) = lines.next() {
        let tokens = line.split_ascii_whitespace().collect_vec();
        if tokens[0] == "$" {
            // command
            match tokens[1] {
                "cd" => {
                    cwd = new_cwd(&cwd, tokens[2]);
                    fs.entry(cwd.to_owned()).or_insert(HashMap::new());
                }
                "ls" => {}
                s => {
                    panic!("invalid command `{s}`")
                }
            }
        } else {
            // file entry
            if let Ok(size) = tokens[0].parse() {
                fs.entry(cwd.to_owned()).and_modify(|e| {
                    e.insert(tokens[1].into(), DirEntry::File(size));
                });
            }
            // dir entry
            else {
                fs.entry(cwd.to_owned() + tokens[1] + "/").or_insert(HashMap::new());
                fs.entry(cwd.to_owned()).and_modify(|e| {
                    e.insert(tokens[1].into(), DirEntry::Directory);
                });
            }
        }
    }

    fs
}

const AVAIL_DISK: u64 = 70000000;
const MIN_FREE: u64 = 30000000;

#[aoc(day7, part1)]
fn part1(fs: &Filesystem) -> u64 {
    fs.keys()
        .map(|path| dir_usage(&fs, path))
        .filter(|v| *v <= 100000)
        .sum()
}

#[aoc(day7, part2)]
fn part2(fs: &Filesystem) -> u64 {
    let mut usages = fs.keys().map(|path| dir_usage(&fs, path)).sorted().collect_vec();

    let total_usage = usages.pop().unwrap(); // sorted list, largest dir will always be the root which can't be deleted
    let need_to_free_at_least = MIN_FREE - (AVAIL_DISK - total_usage);

    *usages.iter().find(|s| **s >= need_to_free_at_least).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "$ cd /
$ ls
dir a
14848514 b.txt
8504156 c.dat
dir d
$ cd a
$ ls
dir e
29116 f
2557 g
62596 h.lst
$ cd e
$ ls
584 i
$ cd ..
$ cd ..
$ cd d
$ ls
4060174 j
8033020 d.log
5626152 d.ext
7214296 k";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 95437);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 24933642);
    }
}
