#![allow(unused_variables)]
#![allow(dead_code)]

fn instructions(line: &str) -> usize {
    let mut len = 1;
    let bytes = line.as_bytes();

    loop {
        let mut broken = false;
        'outer: for i in 0..len {
            let mut found = None;
            let mut j = i;

            while j < line.len() {
                if bytes[j] != b'?' {
                    if let Some(seen) = found {
                        if seen != bytes[j] {
                            broken = true;
                            break 'outer;
                        }
                    } else {
                        found = Some(bytes[j]);
                    }
                }

                j += len;
            }
        }

        if !broken {
            return len;
        }

        len += 1;
    }
}

pub fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(|line| instructions(line.trim()) as i64)
        .sum()
}

pub fn part2(input: &str) -> i64 {
    instructions(&input.lines().collect::<String>()) as i64
}
