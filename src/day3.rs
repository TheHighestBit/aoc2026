#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashSet;

pub fn part1(input: &str) -> i64 {
    let mut res = 0;
    let mut trees: HashSet<(usize, usize)> = HashSet::new();

    for (y, row) in input.lines().enumerate() {
        for (x, char) in row.chars().enumerate() {
            if char == '#' {
                trees.insert((x, y));
            }
        }
    }

    for (x1, y1) in trees.iter() {
        for (x2, y2) in trees.iter() {
            if x1 == x2 && y2 > y1 {
                if trees.contains(&(x1 + y2 - y1, *y1)) && trees.contains(&(x1 + y2 - y1, *y2)) {
                    res += 1;
                }
            }
        }
    }

    res
}

pub fn part2(input: &str) -> i64 {
    let mut res = 0;
    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    let w = input.lines().nth(1).unwrap().trim().len();
    let h = input.lines().count();

    for (y, row) in input.lines().enumerate() {
        for (x, char) in row.chars().enumerate() {
            if char == '#' {
                trees.insert((x, y));
            }
        }
    }

    for (x1, y1) in trees.iter() {
        for (x2, y2) in trees.iter() {
            if x2 <= x1 && y2 > y1 {
                let rot = x1 - x2;
                let side = y2 - y1 + rot;

                if trees.contains(&(x2 + side, y1 + rot))
                    && trees.contains(&(x2 + side - rot, y1 + side))
                {
                    res += 1;
                }
            }
        }
    }

    res
}
