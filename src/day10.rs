#![allow(unused_variables)]
#![allow(dead_code)]

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn into_grid(lines: &[&str]) -> Vec<Vec<char>> {
    lines.iter().map(|line| line.chars().collect()).collect()
}

// Gives the best possible assignment of robots to shelters
fn best(r: usize, used: usize, cost: &[Vec<Option<i64>>]) -> Option<i64> {
    if r == cost.len() {
        return Some(0);
    }

    let mut min = None;
    for s in 0..cost[r].len() {
        if used & (1 << s) != 0 {
            continue;
        }

        let Some(c) = cost[r][s] else { continue };
        let Some(rest) = best(r + 1, used | (1 << s), cost) else {
            continue;
        };

        if min.map_or(true, |m| c + rest < m) {
            min = Some(c + rest);
        }
    }

    min
}

fn solve_grid(grid: Vec<Vec<char>>) -> i64 {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, symbol) in row.iter().enumerate() {
            match symbol {
                '@' => robots.push((x, y)),
                'S' => shelters.push((x, y)),
                _ => (),
            }
        }
    }

    // costs[r][s] = distance from robot r to shelter s, None if unreachable
    let mut costs: Vec<Vec<Option<i64>>> = Vec::new();

    for &start in &robots {
        let mut queue = VecDeque::new();
        let mut dists: HashMap<(usize, usize), i64> = HashMap::new();
        let mut visited: HashSet<(usize, usize)> = HashSet::new();

        visited.insert(start);
        dists.insert(start, 0);
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            for (dx, dy) in DIRS {
                let next = (pos.0.wrapping_add_signed(dx), pos.1.wrapping_add_signed(dy));
                let cell = grid[next.1][next.0];

                if cell != '#' && !visited.contains(&next) {
                    dists.insert(next, dists[&pos] + 1);
                    visited.insert(next);
                    queue.push_back(next);
                }
            }
        }

        costs.push(shelters.iter().map(|s| dists.get(s).copied()).collect());
    }

    best(0, 0, &costs).expect("no way to shelter every robot")
}

pub fn part1(input: &str) -> i64 {
    input
        .lines()
        .collect::<Vec<&str>>()
        .split(|l| l.trim().is_empty())
        .map(into_grid)
        .map(solve_grid)
        .product()
}

/// Below is part 2 by Claude. I first tried to solve it by simple BFS
/// where each state is the position of all robots at once, only moved
/// via broadcast. It gives the correct solution but is way too slow for
/// the case with 10+ robots.
///
/// Claude divided them into groups and then ran BFS on each group individually.
/// It then took the worse group and used that dinstace for the full A*.

const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// Moves every robot one step in the given direction, if it is able to
fn broadcast(
    grid: &[Vec<char>],
    robots: &[(usize, usize)],
    dx: isize,
    dy: isize,
) -> Vec<(usize, usize)> {
    let mut next = robots.to_vec();
    let mut moved = vec![false; next.len()];

    // A robot may look blocked only because the robot in front of it
    // hasn't been processed yet, so re-check until nothing changes.
    // Each robot still moves at most once (see `moved`).
    let mut changed = true;
    while changed {
        changed = false;

        for i in 0..next.len() {
            if moved[i] {
                continue;
            }

            let pos = next[i];
            let target = (pos.0.wrapping_add_signed(dx), pos.1.wrapping_add_signed(dy));
            let cell = grid[target.1][target.0];

            if cell != '#' && !next.contains(&target) {
                next[i] = target;
                moved[i] = true;
                changed = true;
            }
        }
    }

    // No sorting any more: robot i must stay at index i
    next
}

// Every cell a robot could ever stand on (the part 1 BFS without distances)
fn reachable(grid: &[Vec<char>], start: (usize, usize)) -> HashSet<(usize, usize)> {
    let mut queue = VecDeque::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    visited.insert(start);
    queue.push_back(start);

    while let Some(pos) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let next = (pos.0.wrapping_add_signed(dx), pos.1.wrapping_add_signed(dy));
            let cell = grid[next.1][next.0];

            if cell != '#' && !visited.contains(&next) {
                visited.insert(next);
                queue.push_back(next);
            }
        }
    }

    visited
}

// Solves a small group of robots exactly, ignoring all other robots.
// Returns, for every state the group can get into, the fewest instructions
// needed until the whole group is sheltered. States that can never finish
// are missing from the map.
fn group_dists(
    grid: &[Vec<char>],
    start: Vec<(usize, usize)>,
) -> HashMap<Vec<(usize, usize)>, i64> {
    // Step 1: walk forward to find every state, remembering for each
    // state which states lead into it
    let mut queue = VecDeque::new();
    let mut prevs: HashMap<Vec<(usize, usize)>, Vec<Vec<(usize, usize)>>> = HashMap::new();

    prevs.insert(start.clone(), Vec::new());
    queue.push_back(start);

    while let Some(state) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let next = broadcast(grid, &state, dx, dy);

            if !prevs.contains_key(&next) {
                prevs.insert(next.clone(), Vec::new());
                queue.push_back(next.clone());
            }

            prevs.get_mut(&next).unwrap().push(state.clone());
        }
    }

    // Step 2: BFS backwards from every finished state
    let mut queue = VecDeque::new();
    let mut dists: HashMap<Vec<(usize, usize)>, i64> = HashMap::new();

    for state in prevs.keys() {
        if state.iter().all(|pos| grid[pos.1][pos.0] == 'S') {
            dists.insert(state.clone(), 0);
            queue.push_back(state.clone());
        }
    }

    while let Some(state) = queue.pop_front() {
        for prev in &prevs[&state] {
            if !dists.contains_key(prev) {
                dists.insert(prev.clone(), dists[&state] + 1);
                queue.push_back(prev.clone());
            }
        }
    }

    dists
}

fn solve_grid2(grid: Vec<Vec<char>>) -> i64 {
    let mut robots = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, symbol) in row.iter().enumerate() {
            if *symbol == '@' {
                robots.push((x, y));
            }
        }
    }

    // Split the robots into groups that are small enough to solve exactly.
    // A group's state count is at most the product of its robots' cell counts.
    const LIMIT: usize = 200_000;
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group = Vec::new();
    let mut size = 1;
    let mut claimed: HashSet<(usize, usize)> = HashSet::new();

    for (i, &robot) in robots.iter().enumerate() {
        let cells = reachable(&grid, robot);

        // Everything below relies on robots never being able to meet
        for &cell in &cells {
            assert!(claimed.insert(cell), "two robots share a section");
        }

        if !group.is_empty() && size * cells.len() > LIMIT {
            groups.push(group);
            group = Vec::new();
            size = 1;
        }

        group.push(i);
        size *= cells.len();
    }
    groups.push(group);

    // tables[g] = exact answers for group g on its own
    let mut tables = Vec::new();
    for group in &groups {
        let start = group.iter().map(|&i| robots[i]).collect();
        tables.push(group_dists(&grid, start));
    }

    // The whole puzzle can't be faster than its slowest group.
    // None means some group can never finish from this state.
    let estimate = |state: &Vec<(usize, usize)>| -> Option<i64> {
        let mut max = 0;
        for (group, table) in groups.iter().zip(&tables) {
            let part: Vec<(usize, usize)> = group.iter().map(|&i| state[i]).collect();
            max = max.max(*table.get(&part)?);
        }
        Some(max)
    };

    // A*: like the BFS, but always continue from the state where
    // steps so far + estimated steps left is smallest
    let mut heap = BinaryHeap::new();
    let mut dists: HashMap<Vec<(usize, usize)>, i64> = HashMap::new();

    dists.insert(robots.clone(), 0);
    heap.push(Reverse((estimate(&robots).unwrap(), robots)));

    while let Some(Reverse((_, state))) = heap.pop() {
        let steps = dists[&state];

        if state.iter().all(|pos| grid[pos.1][pos.0] == 'S') {
            return steps;
        }

        for (dx, dy) in DIRS {
            let next = broadcast(&grid, &state, dx, dy);
            let Some(left) = estimate(&next) else {
                continue;
            };

            if !dists.contains_key(&next) || steps + 1 < dists[&next] {
                dists.insert(next.clone(), steps + 1);
                heap.push(Reverse((steps + 1 + left, next)));
            }
        }
    }

    panic!("no way to shelter every robot")
}

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .collect::<Vec<&str>>()
        .split(|l| l.trim().is_empty())
        .map(into_grid)
        .map(solve_grid2)
        .product()
}
