// https://adventofcode.com/2026/day/10

use std::{
    collections::{HashMap, VecDeque},
    fs,
};

fn part1(input: &str) -> u64 {
    let mut res: u64 = 1;

    for grid_map in input.split("\r\n\r\n").into_iter() {
        let grid: Vec<Vec<char>> = grid_map
            .split("\r\n")
            .map(|s| s.chars().collect())
            .collect();

        let mut bot_loc: Vec<(usize, usize)> = Vec::new();

        for (i, chr) in grid[1].iter().enumerate() {
            if chr == &'@' {
                bot_loc.push((1, i));
            }
        }

        let mut instructions: u32 = 0;

        for loc in bot_loc {
            let mut queue: VecDeque<(usize, usize)> = VecDeque::from([loc]);
            let mut dist: HashMap<(usize, usize), u32> = HashMap::from([(loc, 0)]);
            let mut found: bool = false;

            let dirs: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

            while let Some((x, y)) = queue.pop_front() {
                if found == true {
                    break;
                }

                for (dx, dy) in dirs {
                    let nx = (x as isize + dx) as usize;
                    let ny = (y as isize + dy) as usize;

                    if dist.contains_key(&(nx, ny)) {
                        continue;
                    }

                    if grid[nx][ny] == '.' {
                        queue.push_back((nx, ny));
                        dist.insert((nx, ny), dist[&(x, y)] + 1);
                        continue;
                    }

                    if grid[nx][ny] == 'S' {
                        instructions += dist[&(x, y)] + 1;
                        found = true;
                        break;
                    }
                }
            }
        }

        res *= instructions as u64;
    }

    res
}

fn part2(input: &str) -> u32 {
    0
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

