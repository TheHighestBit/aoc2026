#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashMap;

use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;

pub fn part1(input: &str) -> i64 {
    let mut g = UnGraphMap::<i64, ()>::new();

    for line in input.lines() {
        let (from, rest) = line.split_once('-').unwrap();
        let from: i64 = from.parse().unwrap();
        for to in rest.split(',') {
            g.add_edge(from, to.parse().unwrap(), ());
        }
    }

    // Center of the graph is the node that has equal distance to all corners (nodes with degree 2)
    let corners: Vec<i64> = g.nodes().filter(|&n| g.neighbors(n).count() == 2).collect();
    let dists: Vec<_> = corners
        .iter()
        .map(|&c| dijkstra(&g, c, None, |_| 1))
        .collect();

    g.nodes()
        .find(|n| dists.iter().all(|d| d[n] == dists[0][n]))
        .unwrap()
}

pub fn part2(input: &str) -> String {
    let mut g = UnGraphMap::<i64, ()>::new();

    for line in input.lines() {
        let (from, rest) = line.split_once('-').unwrap();
        let from: i64 = from.parse().unwrap();
        for to in rest.split(',') {
            g.add_edge(from, to.parse().unwrap(), ());
        }
    }

    let corners: Vec<i64> = g.nodes().filter(|&n| g.neighbors(n).count() == 2).collect();
    let c0 = corners[0];
    let d0 = dijkstra(&g, c0, None, |_| 1i64);

    // The opposite corner is 2m away and the two adjacent corners are m away
    let m = corners.iter().map(|c| d0[c]).max().unwrap() / 2;
    let c1 = *corners.iter().find(|&c| d0[c] == m).unwrap();
    let d1 = dijkstra(&g, c1, None, |_| 1i64);

    // All coords can be worked out from the distances to the two corners
    let local: HashMap<i64, (i64, i64)> = g
        .nodes()
        .map(|v| {
            let x = (d0[&v] - d1[&v] + m) / 2;
            (v, (x, d0[&v] - x))
        })
        .collect();

    // Now just try all orientations and translations until we find one that matches the targets
    #[allow(clippy::type_complexity)]
    let syms: [fn(i64, i64) -> (i64, i64); 8] = [
        |x, y| (x, y),
        |x, y| (-y, x),
        |x, y| (-x, -y),
        |x, y| (y, -x),
        |x, y| (-x, y),
        |x, y| (y, x),
        |x, y| (x, -y),
        |x, y| (-y, -x),
    ];
    let targets = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    for f in syms {
        let (x1, y1) = local[&1];
        let (ax, ay) = f(x1, y1);
        let (tx, ty) = (47 - ax, 30 - ay);

        let place = |id: i64| {
            let (x, y) = local[&id];
            let (rx, ry) = f(x, y);
            (rx + tx, ry + ty)
        };

        if targets.iter().all(|&(id, pos)| place(id) == pos) {
            let (x, y) = place(2026);
            return format!("{x},{y}");
        }
    }

    "No solution found".to_string()
}
