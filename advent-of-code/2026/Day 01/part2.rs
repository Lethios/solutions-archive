// https://adventofcode.com/2026/day/2

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs,
};

fn part2(input: &str) -> u32 {
    let mut hmap: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        hmap.entry(line.parse().unwrap())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut heap: BinaryHeap<Reverse<(&u32, &u32)>> = BinaryHeap::with_capacity(hmap.len());

    for (k, v) in hmap.iter() {
        heap.push(Reverse((v, k)));
    }

    let Reverse((_, a)) = heap.pop().unwrap();
    let Reverse((_, b)) = heap.pop().unwrap();
    let Reverse((_, c)) = heap.pop().unwrap();

    return a * b * c;
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 2: {}", part2(&input));
}

