// https://adventofcode.com/2026/day/2

use std::{collections::HashMap, fs};

fn part2(input: &str) -> u32 {
    let letter_map: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut freq_map: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

    for chr in input.trim().chars() {
        freq_map.entry(chr).and_modify(|c| *c += 1);
    }

    let mut pos: u32 = 0;
    let mut res: u32 = 0;

    for key in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let freq = freq_map[&key];

        if freq == 0 {
            continue;
        }

        let target = letter_map[&key];
        let mut dist = (target + 6 - pos) % 6;

        if dist == 0 {
            dist = 6;
        }

        res += dist + 6 * (freq - 1);
        pos = target;
    }

    res
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 2: {}", part2(&input));
}

