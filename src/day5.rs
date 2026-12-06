#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Digit(u32),
    Mul(u32),
    Div(u32),
    Map(u32, u32),
    Oct,
    Bksp,
}

fn apply(val: &i64, button: &Button) -> i64 {
    match button {
        Button::Digit(d) => val * 10 + *d as i64,
        Button::Mul(d) => val * *d as i64,
        Button::Div(d) => val / *d as i64,
        Button::Map(s, t) => val
            .to_string()
            .replace(&s.to_string(), &t.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{:o}", val).parse().unwrap(),
        Button::Bksp => {
            if val > &9 {
                val / 10
            } else {
                0
            }
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut res = Vec::new();

    for button in input.split_ascii_whitespace() {
        match button.chars().nth(1).unwrap() {
            d @ '0'..='9' => match button.chars().nth(2).unwrap() {
                '-' => res.push(Button::Map(
                    d.to_digit(10).unwrap(),
                    button.chars().nth(4).unwrap().to_digit(10).unwrap(),
                )),
                _ => res.push(Button::Digit(d.to_digit(10).unwrap())),
            },
            '*' => res.push(Button::Mul(
                button.chars().nth(2).unwrap().to_digit(10).unwrap(),
            )),
            '/' => res.push(Button::Div(
                button.chars().nth(2).unwrap().to_digit(10).unwrap(),
            )),
            'o' => res.push(Button::Oct),
            'b' => res.push(Button::Bksp),
            _ => panic!("Unknown button: {}", button),
        }
    }

    res
}

pub fn part1(input: &str) -> i64 {
    let buttons = parse_buttons(input);
    let mut reachable: HashSet<i64> = HashSet::from([0]);

    for _ in 0..3 {
        let next: Vec<_> = reachable
            .iter()
            .flat_map(|&val| buttons.iter().map(move |b| apply(&val, b)))
            .collect();
        reachable.extend(next);
    }

    reachable.iter().sum()
}

pub fn part2(input: &str) -> i64 {
    let buttons = parse_buttons(input);
    let mut reachable: HashSet<i64> = HashSet::from([0]);
    let mut old = 0;

    while reachable.len() != old {
        let next: Vec<_> = reachable
            .iter()
            .flat_map(|&val| buttons.iter().map(move |b| apply(&val, b)))
            .filter(|&v| v <= 9999)
            .collect();
        old = reachable.len();
        reachable.extend(next);
    }

    reachable.iter().sum()
}
