#![allow(unused_variables)]
#![allow(dead_code)]

fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let l = seed.len() as u64;
    while p > l {
        let q = p - l;
        let mut n = (((8.0 * q as f64 + 1.0).sqrt() - 1.0) / 2.0).ceil() as u64;

        while n * (n + 1) / 2 < q {
            n += 1;
        }
        while n * (n - 1) / 2 >= q {
            n -= 1;
        }

        let k = q - n * (n - 1) / 2;
        p = 2 * n - k;
    }

    seed[(p - 1) as usize]
}

pub fn part1(input: &str) -> String {
    let v: Vec<&str> = input
        .lines()
        .map(|l| l.rsplit_once(' ').unwrap().1)
        .collect();
    let seed = v[0];
    let start: usize = v[1].parse().unwrap();
    let len: usize = v[2].parse().unwrap();

    let mut s = String::from(seed);
    let mut n = 0;

    while s.len() < start + len {
        let rev: String = s[n..2 * n + 1].chars().rev().collect();
        s.push_str(&rev);

        n += 1;
    }

    s[start - 1..start - 1 + len].to_string()
}

pub fn part2(input: &str) -> String {
    let v: Vec<&str> = input
        .lines()
        .map(|l| l.rsplit_once(' ').unwrap().1)
        .collect();
    let seed = v[0];
    let start = v[1].parse::<usize>().unwrap() + 100_000_000_000_000;
    let len: usize = v[2].parse().unwrap();

    (start..start + len)
        .map(|p| char_at(seed.as_bytes(), p as u64) as char)
        .collect()
}
