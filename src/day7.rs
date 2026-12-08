#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Debug)]
enum Location {
    Raw(i64, i64),           // A is at 10606,13707
    From(String, i64, i64),  // B is +17,-161 from A
    Between(String, String), // D is between E and B
}

fn pair(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_line(line: &str) -> (String, Location) {
    let words: Vec<&str> = line.split_whitespace().collect();

    let (name, loc) = match words[..] {
        [name, "is", "at", xy] => {
            let (x, y) = pair(xy);
            (name, Location::Raw(x, y))
        }
        [name, "is", xy, "from", other] => {
            let (x, y) = pair(xy);
            (name, Location::From(other.to_string(), x, y))
        }
        [name, "is", "between", a, "and", b] => {
            (name, Location::Between(a.to_string(), b.to_string()))
        }
        _ => panic!("BROKEN"),
    };

    (name.to_string(), loc)
}

fn parse_locations(input: &str) -> HashMap<String, Location> {
    input.lines().map(parse_line).collect()
}

fn solve_location(
    loc: &str,
    locations: &HashMap<String, Location>,
    solved: &mut HashMap<String, (i64, i64)>,
) -> (i64, i64) {
    if let Some(coords) = solved.get(loc) {
        return *coords;
    }

    let solved_coords = match locations.get(loc).unwrap() {
        Location::Raw(x, y) => (*x, *y),
        Location::From(start, x, y) => {
            let solved_start = solve_location(start, locations, solved);
            (x + solved_start.0, y + solved_start.1)
        }
        Location::Between(start, end) => {
            let solved_start = solve_location(start, locations, solved);
            let solved_end = solve_location(end, locations, solved);

            (
                (solved_start.0 + solved_end.0) / 2,
                (solved_start.1 + solved_end.1) / 2,
            )
        }
    };

    solved.insert(loc.to_string(), solved_coords);
    solved_coords
}

#[derive(Clone, Default)]
struct Eq {
    coef: HashMap<usize, f64>,
    rhs: [f64; 2], // x and y solved together
}

const EPS: f64 = 1e-9;

impl Eq {
    /// self -= k * other
    fn sub_scaled(&mut self, k: f64, other: &Eq) {
        for (&v, &c) in &other.coef {
            let e = self.coef.entry(v).or_insert(0.0);
            *e -= k * c;
            if e.abs() < EPS {
                self.coef.remove(&v);
            }
        }
        self.rhs[0] -= k * other.rhs[0];
        self.rhs[1] -= k * other.rhs[1];
    }
}

fn solve_linear(input: &str) -> HashMap<String, (i64, i64)> {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    let mut id = |s: &str| -> usize {
        *ids.entry(s.to_string()).or_insert_with(|| {
            names.push(s.to_string());
            names.len() - 1
        })
    };

    let mut eqs = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (name, loc) = parse_line(line);
        let p = id(&name);
        let mut eq = Eq::default();
        match loc {
            Location::Raw(x, y) => {
                eq.coef.insert(p, 1.0);
                eq.rhs = [x as f64, y as f64];
            }
            Location::From(start, dx, dy) => {
                let s = id(&start);
                eq.coef.insert(p, 1.0);
                eq.coef.insert(s, -1.0);
                eq.rhs = [dx as f64, dy as f64];
            }
            Location::Between(a, b) => {
                let (a, b) = (id(&a), id(&b));
                eq.coef.insert(p, 2.0);
                *eq.coef.entry(a).or_insert(0.0) -= 1.0;
                *eq.coef.entry(b).or_insert(0.0) -= 1.0;
            }
        }
        eqs.push(eq);
    }

    // Invariant: each pivot row has coefficient 1 on its pivot
    // and mentions no other pivot variable.
    let mut pivots: HashMap<usize, Eq> = HashMap::new();
    // var -> pivot rows mentioning it, so substitution doesn't scan everything
    let mut users: HashMap<usize, Vec<usize>> = HashMap::new();

    for mut eq in eqs {
        let present: Vec<usize> = eq
            .coef
            .keys()
            .copied()
            .filter(|v| pivots.contains_key(v))
            .collect();
        for v in present {
            if let Some(&k) = eq.coef.get(&v) {
                eq.sub_scaled(k, &pivots[&v]);
            }
        }

        let Some((&p, &c)) = eq
            .coef
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        else {
            continue; // redundant equation
        };
        let inv = 1.0 / c;
        for val in eq.coef.values_mut() {
            *val *= inv;
        }
        eq.coef.insert(p, 1.0);
        eq.rhs = [eq.rhs[0] * inv, eq.rhs[1] * inv];

        if let Some(rows) = users.remove(&p) {
            for r in rows {
                let Some(row) = pivots.get_mut(&r) else {
                    continue;
                };
                if let Some(&k) = row.coef.get(&p) {
                    row.sub_scaled(k, &eq);
                    for &v in eq.coef.keys() {
                        if v != r && row.coef.contains_key(&v) {
                            users.entry(v).or_default().push(r);
                        }
                    }
                }
            }
        }
        for &v in eq.coef.keys() {
            if v != p {
                users.entry(v).or_default().push(p);
            }
        }
        pivots.insert(p, eq);
    }

    // Determined = pivot row mentions nothing but itself.
    pivots
        .iter()
        .filter(|(_, row)| row.coef.len() == 1)
        .map(|(&v, row)| {
            (
                names[v].clone(),
                (row.rhs[0].round() as i64, row.rhs[1].round() as i64),
            )
        })
        .collect()
}

pub fn part1(input: &str) -> String {
    let locations = parse_locations(input);
    let mut solved = HashMap::new();

    let (x, y) = solve_location("SHOVEL", &locations, &mut solved);
    format!("{x},{y}")
}

// Part 2 courtesy of Claude. Cba writing a linear solver.
//
// The graph approach fails because you get two locations that depend
// only on eachother and nothing else. Basically you need to look at
// all locations at once to have enough information and since each relation
// is linear, you can just solve it as a linear system of equations.
pub fn part2(input: &str) -> String {
    let (x, y) = solve_linear(input)["X"];
    format!("{x},{y}")
}
