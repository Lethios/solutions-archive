// https://adventofcode.com/2026/day/1

use std::{
    collections::{BinaryHeap, HashMap},
    fs,
};

fn part1(input: &str) -> u32 {
    let mut hmap: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        hmap.entry(line.parse().unwrap())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut heap: BinaryHeap<(&u32, &u32)> = BinaryHeap::with_capacity(hmap.len());

    for (k, v) in hmap.iter() {
        heap.push((v, k));
    }

    return heap.pop().unwrap().1 * heap.pop().unwrap().1 * heap.pop().unwrap().1;
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
}


