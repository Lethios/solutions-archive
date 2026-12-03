// https://adventofcode.com/2026/day/3

use std::{collections::HashSet, fs};

fn part2(input: &str) -> u32 {
    let mut res: u32 = 0;

    let mut trees: HashSet<(isize, isize)> = HashSet::new();

    for (i, line) in input.lines().enumerate() {
        for (j, chr) in line.chars().enumerate() {
            if chr == '#' {
                trees.insert((j as isize, i as isize));
            }
        }
    }

    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            if (x1, y1) == (x2, y2) {
                continue;
            }

            let p1_p2 = (x2 - x1, y2 - y1);

            if trees.contains(&(x1 - p1_p2.1, y1 + p1_p2.0))
                && trees.contains(&(x2 - p1_p2.1, y2 + p1_p2.0))
            {
                res += 1;
            }
        }
    }

    res / 4
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 2: {}", part2(&input));
}

