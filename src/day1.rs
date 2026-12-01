#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashMap;

pub fn part1(input: &str) -> i64 {
    let mut map = HashMap::new();
    input
        .lines()
        .map(|num| num.parse::<i64>().unwrap())
        .for_each(|num| *map.entry(num).or_default() += 1);

    let mut pairs: Vec<(i64, i64)> = map.into_iter().collect();
    pairs.sort_by_key(|&(_, value)| value);

    pairs
        .last_chunk::<3>()
        .unwrap()
        .iter()
        .map(|pair| pair.0)
        .product()
}

pub fn part2(input: &str) -> i64 {
    let mut map = HashMap::new();
    input
        .lines()
        .map(|num| num.parse::<i64>().unwrap())
        .for_each(|num| *map.entry(num).or_default() += 1);

    let mut pairs: Vec<(i64, i64)> = map.into_iter().collect();
    pairs.sort_by_key(|&(_, value)| value);

    pairs
        .first_chunk::<3>()
        .unwrap()
        .iter()
        .map(|pair| pair.0)
        .product()
}
