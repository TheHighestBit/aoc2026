#![allow(unused_variables)]
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Trace {
    Obs,
    Dam,
    Ver,
    Hor,
    BR,
    BL,
    AR,
    AL,
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '#' => Trace::Obs,
            '.' => Trace::Dam,
            '|' => Trace::Ver,
            '-' => Trace::Hor,
            'F' => Trace::BR,
            '7' => Trace::BL,
            'L' => Trace::AR,
            'J' => Trace::AL,
            _ => panic!("Unknown trace char!"),
        }
    }
}

impl Trace {
    fn print_time(self) -> i64 {
        match self {
            Trace::Ver => 2,
            Trace::Hor => 3,
            Trace::BR => 5,
            Trace::BL => 7,
            Trace::AR => 11,
            Trace::AL => 13,
            Trace::Obs | Trace::Dam => 0,
        }
    }

    /// Which sides this tile connects to: [up, right, down, left]
    fn conn(self) -> [bool; 4] {
        match self {
            Trace::Ver => [true, false, true, false],
            Trace::Hor => [false, true, false, true],
            Trace::BR => [false, true, true, false],
            Trace::BL => [false, false, true, true],
            Trace::AR => [true, true, false, false],
            Trace::AL => [true, false, false, true],
            Trace::Obs | Trace::Dam => [false; 4],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
    Yes,
    No,
    Maybe,
}

fn parse_grid(input: &str) -> Vec<Vec<Trace>> {
    let mut res: Vec<Vec<Trace>> = input
        .lines()
        .map(|line| {
            std::iter::once(Trace::Obs)
                .chain(line.chars().map(Trace::from))
                .chain(std::iter::once(Trace::Obs))
                .collect()
        })
        .collect();

    let width = res[0].len();
    res.insert(0, vec![Trace::Obs; width]);
    res.push(vec![Trace::Obs; width]);
    res
}

/// The neighbour of (r, c) in direction d (0 = up, 1 = right, 2 = down, 3 = left)
fn step(r: usize, c: usize, d: usize) -> (usize, usize) {
    match d {
        0 => (r - 1, c),
        1 => (r, c + 1),
        2 => (r + 1, c),
        _ => (r, c - 1),
    }
}

/// Leave the damaged tile (r, c) in direction d and follow the wire until it
/// reaches the damaged tile at its other end. Returns that tile and the number
/// of tiles on the path (both ends included).
fn follow(grid: &[Vec<Trace>], r: usize, c: usize, mut d: usize) -> ((usize, usize), usize) {
    let (mut r, mut c) = step(r, c, d);
    let mut len = 2;

    while grid[r][c] != Trace::Dam {
        // leave through the side we did not come in by
        let came_from = (d + 2) % 4;
        d = (0..4)
            .find(|&x| x != came_from && grid[r][c].conn()[x])
            .unwrap();
        (r, c) = step(r, c, d);
        len += 1;
    }

    ((r, c), len)
}

fn solve(input: &str, single_loop: bool) -> i64 {
    let mut grid = parse_grid(input);
    let (h, w) = (grid.len(), grid[0].len());
    let total = grid.iter().flatten().filter(|&&t| t != Trace::Obs).count();

    let mut changed = true;
    while changed {
        changed = false;
        for r in 1..h - 1 {
            for c in 1..w - 1 {
                if grid[r][c] != Trace::Dam {
                    continue;
                }

                // part 1: does the neighbour on each side connect to us?
                let mut links = [0, 1, 2, 3].map(|d| {
                    let (nr, nc) = step(r, c, d);
                    match grid[nr][nc] {
                        Trace::Dam => Link::Maybe,
                        t if t.conn()[(d + 2) % 4] => Link::Yes,
                        _ => Link::No,
                    }
                });
                let yes = links.iter().filter(|&&l| l == Link::Yes).count();

                // part 2: if we are one end of a wire, we may not connect
                // straight to its other end, since that would close the loop early.
                if single_loop && yes == 1 {
                    let d = links.iter().position(|&l| l == Link::Yes).unwrap();
                    let (other_end, len) = follow(&grid, r, c, d);
                    if len < total {
                        for (x, link) in links.iter_mut().enumerate() {
                            if *link == Link::Maybe && step(r, c, x) == other_end {
                                *link = Link::No;
                            }
                        }
                    }
                }
                let maybe = links.iter().filter(|&&l| l == Link::Maybe).count();

                let conn = if yes == 2 {
                    links.map(|l| l == Link::Yes)
                } else if yes + maybe == 2 {
                    links.map(|l| l != Link::No)
                } else {
                    continue;
                };

                grid[r][c] = match conn {
                    [true, true, false, false] => Trace::AR,  // L
                    [true, false, true, false] => Trace::Ver, // |
                    [true, false, false, true] => Trace::AL,  // J
                    [false, true, true, false] => Trace::BR,  // F
                    [false, true, false, true] => Trace::Hor, // -
                    [false, false, true, true] => Trace::BL,  // 7
                    _ => unreachable!(),
                };
                changed = true;
            }
        }
    }

    if single_loop {
        let left = grid.iter().flatten().filter(|&&t| t == Trace::Dam).count();
        assert_eq!(left, 0, "{left} tiles could not be deduced");
    }

    let mut sum = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, tile) in row.iter().enumerate() {
            sum += tile.print_time() * (r as i64 + 1000 * (c as i64 - 1));
        }
    }

    sum
}

pub fn part1(input: &str) -> i64 {
    solve(input, false)
}

pub fn part2(input: &str) -> i64 {
    solve(input, true)
}
