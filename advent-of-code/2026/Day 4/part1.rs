// https://adventofcode.com/2026/day/4

use std::fs;

fn test(barcode: &str) -> u32 {
    let n = barcode.len();
    let code = barcode.as_bytes();

    for min_chars in 1..=n {
        let mut valid = true;
        let mut check: Vec<Option<u8>> = vec![None; min_chars];

        for idx in 0..n {
            let rem = idx % min_chars;

            if code[idx] == b'?' {
                continue;
            }

            if check[rem] == None {
                check[rem] = Some(code[idx]);
                continue;
            }

            if check[rem] == Some(code[idx]) {
                continue;
            }

            valid = false;
            break;
        }

        if valid {
            return min_chars as u32;
        }
    }

    0
}

fn part1(input: &str) -> u32 {
    let mut res = 0;

    for line in input.lines() {
        res += test(line);
    }

    res
}

fn main() {
    let input: String = fs::read_to_string("input.txt").expect("Failed to read input file");

    println!("Part 1: {}", part1(&input));
}

