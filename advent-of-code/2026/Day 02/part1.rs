// https://adventofcode.com/2026/day/2

use std::{collections::HashMap, fs};

fn part1(input: &str) -> u32 {
    let letter: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut pos: u32 = 0;
    let mut res: u32 = 0;

    for chr in input.trim().chars() {
        let num: u32 = letter[&chr];

        if num <= pos {
            res += 6 - pos;
            pos = 0;
        }

        res += num - pos;
        pos = num;
    }

    res
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
}

