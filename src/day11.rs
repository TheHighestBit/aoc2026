#![allow(unused_variables)]
#![allow(dead_code)]

enum Op {
    Add(i64, Option<char>, Option<i64>), // (value to add, >/<, if compare value)
    Sub(i64, Option<char>, Option<i64>),
}

impl From<&str> for Op {
    fn from(value: &str) -> Self {
        let parts: Vec<&str> = value.split_ascii_whitespace().collect();
        if parts.len() == 5 {
            // No if condition
            if parts[3] == "+" {
                Op::Add(parts[4].parse().unwrap(), None, None)
            } else {
                Op::Sub(parts[2].parse().unwrap(), None, None)
            }
        } else {
            if parts[3] == "+" {
                Op::Add(
                    parts[4].parse().unwrap(),
                    Some(parts[7].chars().next().unwrap()),
                    Some(parts[8].parse().unwrap()),
                )
            } else {
                Op::Sub(
                    parts[2].parse().unwrap(),
                    Some(parts[7].chars().next().unwrap()),
                    Some(parts[8].parse().unwrap()),
                )
            }
        }
    }
}

type Range = (i64, i64); // inclusive (lo, hi)

fn clip(ranges: &[Range], lo: i64, hi: i64) -> Vec<Range> {
    ranges
        .iter()
        .map(|&(a, b)| (a.max(lo), b.min(hi)))
        .filter(|(a, b)| a <= b)
        .collect()
}

fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_unstable();
    let mut merged: Vec<Range> = Vec::new();

    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }

    merged
}

pub fn part1(input: &str) -> i64 {
    let mut res = 2026;
    input.lines().map(Op::from).for_each(|op| match op {
        Op::Add(val, None, None) => res += val,
        Op::Sub(val, None, None) => res = val - res,
        Op::Add(val, Some(comp), Some(comp_val)) => {
            if comp == '>' && res > comp_val || comp == '<' && res < comp_val {
                res += val;
            }
        }
        Op::Sub(val, Some(comp), Some(comp_val)) => {
            if comp == '>' && res > comp_val || comp == '<' && res < comp_val {
                res = val - res;
            }
        }
        _ => (),
    });

    res
}

pub fn part2(input: &str) -> i64 {
    let mut res: Vec<Range> = vec![(2026, 2026)];
    let ops: Vec<Op> = input.lines().map(Op::from).collect();

    ops.iter().rev().for_each(|op| {
        // Values before the op, assuming it ran
        let ran: Vec<Range> = match op {
            Op::Add(val, _, _) => res.iter().map(|(lo, hi)| (lo - val, hi - val)).collect(),
            Op::Sub(val, _, _) => res.iter().map(|(lo, hi)| (val - hi, val - lo)).collect(),
        };

        res = match op {
            Op::Add(_, None, None) | Op::Sub(_, None, None) => ran,
            Op::Add(_, Some(comp), Some(comp_val)) | Op::Sub(_, Some(comp), Some(comp_val)) => {
                // Ran: value before must pass the condition
                // Didn't run: value is unchanged and must fail the condition
                let (mut ran, skipped) = if *comp == '>' {
                    (
                        clip(&ran, comp_val + 1, i64::MAX),
                        clip(&res, i64::MIN, *comp_val),
                    )
                } else {
                    (
                        clip(&ran, i64::MIN, comp_val - 1),
                        clip(&res, *comp_val, i64::MAX),
                    )
                };
                ran.extend(skipped);
                merge(ran)
            }
            _ => unreachable!(),
        };
    });

    res.iter().map(|(lo, hi)| hi - lo + 1).sum()
}
