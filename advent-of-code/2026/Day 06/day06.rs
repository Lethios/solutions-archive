// https://adventofcode.com/2026/day/6

use std::{
    collections::{HashMap, VecDeque},
    fs,
};

fn part1(input: &str) -> u32 {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in input.lines() {
        let vec: Vec<&str> = line.split("-").collect();
        let node: u32 = vec[0].parse().unwrap();
        let neigh: Vec<u32> = vec[1].split(",").map(|s| s.parse().unwrap()).collect();

        for n in neigh {
            graph.entry(node).or_default().push(n);
            graph.entry(n).or_default().push(node);
        }
    }

    let mut corners: Vec<u32> = Vec::new();

    for (node, neigh) in &graph {
        if neigh.len() == 2 {
            corners.push(*node);
        }
    }

    let mut bfs_dists: Vec<HashMap<u32, u32>> = Vec::with_capacity(4);

    for &corner in &corners {
        let mut queue: VecDeque<u32> = VecDeque::from([corner]);
        let mut dists: HashMap<u32, u32> = HashMap::from([(corner, 0)]);

        while !queue.is_empty() {
            let node = queue.pop_front().unwrap();

            for &neigh in &graph[&node] {
                if dists.contains_key(&neigh) {
                    continue;
                }

                queue.push_back(neigh);
                dists.insert(neigh, dists[&node] + 1);
            }
        }

        bfs_dists.push(dists);
    }

    for v in graph.keys() {
        if bfs_dists[0][v] == bfs_dists[1][v]
            && bfs_dists[1][v] == bfs_dists[2][v]
            && bfs_dists[2][v] == bfs_dists[3][v]
        {
            return *v;
        }
    }

    0
}

fn part2(input: &str) -> u32 {
    0
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

