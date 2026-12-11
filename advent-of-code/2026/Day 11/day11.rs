// https://adventofcode.com/2026/day/11

use std::fs;

fn part1(input: &str) -> i64 {
    let mut acc: i64 = 2026;

    fn eval(acc: i64, lhs: &str, rhs: &str) -> i64 {
        if lhs.parse::<i64>().is_ok() {
            return lhs.parse::<i64>().unwrap() - acc;
        }

        acc + rhs.parse::<i64>().unwrap()
    }

    for line in input.lines() {
        let ins: Vec<&str> = line.split_whitespace().collect();

        if ins.len() <= 5 {
            acc = eval(acc, ins[2], ins[4]);
            continue;
        }

        let mut gt_sign: bool = false;

        if ins[7] == ">" {
            gt_sign = true;
        }

        let num: i64 = ins[8].parse().unwrap();

        if (gt_sign && acc > num) || (!gt_sign && acc < num) {
            acc = eval(acc, ins[2], ins[4]);
        }
    }

    acc
}

fn part2(input: &str) -> i64 {
    0
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

