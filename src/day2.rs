#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashMap;

const fn position(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("NOT GOOD!"),
    }
}

const COLORS: &str = "roygbv";

pub fn part1(input: &str) -> i64 {
    let mut res = 0;
    let mut current = 0;

    for op in input.chars() {
        if op == '\r' {
            break;
        };
        let target = position(op);

        if target < current {
            res += 6 - current + target;
        } else if target == current {
            res += 6;
        } else {
            res += target - current;
        }

        current = target;
    }

    res
}

pub fn part2(input: &str) -> i64 {
    let mut res = 0;
    let mut current = 5;
    let mut prev: usize = 6;

    // Actually a regular old [i64; 6] would work without hashing and allocations
    let mut map: HashMap<char, i64> = HashMap::new();
    input
        .chars()
        .for_each(|char| *map.entry(char).or_default() += 1);

    let reds = map.entry('r').or_default();
    res += *reds * 6;

    while current > 0 {
        let ops = map.entry(COLORS.chars().nth(current).unwrap()).or_default();
        if *ops > 0 {
            res += 6 - prev as i64 + current as i64;
            res += (*ops - 1) * 6;
            prev = current;
        }

        current -= 1;
    }

    res
}
