// https://adventofcode.com/2026/day/8

use std::fs;

fn part1(input: &str) -> String {
    let mut iter = input.lines().into_iter();

    let seed: &str = iter.next().unwrap().split(": ").last().unwrap();
    let start: usize = iter
        .next()
        .unwrap()
        .split(": ")
        .last()
        .map(|s| s.parse::<usize>().unwrap())
        .unwrap();

    let length: usize = iter
        .next()
        .unwrap()
        .split(": ")
        .last()
        .map(|s| s.parse().unwrap())
        .unwrap();

    let mut string: String = seed.to_owned();
    let mut idx: usize = 0;

    while string.len() < start + length {
        let extension: String = string[idx..(2 * idx + 1)]
            .bytes()
            .rev()
            .map(char::from)
            .collect();
        idx += 1;

        string.push_str(&extension);
    }

    string[(start - 1)..(start + length - 1)].to_string()
}

fn part2(input: &str) -> String {
    0
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

