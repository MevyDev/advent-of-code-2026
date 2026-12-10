use arrayvec::ArrayVec;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 6,
    input: "src/input/day06.txt",
    name: "Obscured Airfield",
    p1: part1,
    p2: part2,
};

fn graph_from_input(s: String) -> HashMap<i32, Vec<i32>> {
    let mut res: HashMap<i32, Vec<i32>> = HashMap::with_capacity(2000);
    for l in s.lines() {
        let l: Vec<&str> = l
            .split([',', '-', '\n', ' '])
            .filter(|x| !x.is_empty())
            .collect();
        assert!(!l.is_empty());
        let root: i32 = l[0].parse().unwrap();
        for nv in &l[1..] {
            let nv: i32 = nv.parse().unwrap();
            res.entry(root).or_default().push(nv);
            res.entry(nv).or_default().push(root);
        }
    }
    let _ = res.values().map(|x| assert!(x.len() >= 2 && x.len() <= 4));
    res
}

fn graph_find_corners(g: &HashMap<i32, Vec<i32>>) -> Vec<i32> {
    let corners: Vec<i32> = g
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(i, _)| *i)
        .collect();
    assert!(corners.len() == 4);
    corners
}

fn part1(input: String) -> Option<Solution> {
    let g = graph_from_input(input);

    let mut q: VecDeque<i32> = VecDeque::new();
    let corners = graph_find_corners(&g);
    for c in corners {
        q.push_back(c);
    }

    let mut vis: HashSet<i32> = HashSet::new();
    let mut last_visited = *q.back().unwrap();
    while !q.is_empty() {
        let cv = *q.front().unwrap();
        q.pop_front();
        if vis.contains(&cv) {
            continue;
        }
        vis.insert(cv);
        last_visited = cv;
        for nv in &g[&cv] {
            q.push_back(*nv);
        }
    }

    Some(Solution::from(last_visited))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 6);
}

fn grid_from_graph(g: &HashMap<i32, Vec<i32>>) -> Vec<Vec<i32>> {
    let n = g.len().isqrt();
    let mut grid = vec![vec![0i32; n]; n];
    let mut grid_cand: Vec<Vec<ArrayVec<i32, 4>>> = vec![vec![ArrayVec::new(); n]; n];
    let mut grid_done = vec![vec![false; n]; n];

    let dirs: [(i32, i32); 4] = [(-1, 0), (0, -1), (0, 1), (-1, 0)];

    let is_corner = |x: i32, y: i32| (x == n as i32 - 1 || x == 0) && (y == n as i32 - 1 || y == 0);
    let is_edge = |x: i32, y: i32| (x == n as i32 - 1 || x == 0) ^ (y == n as i32 - 1 || y == 0);
    let is_inbounds = |x: i32, y: i32| x < n as i32 && y < n as i32;

    let cor = graph_find_corners(g)[0];
    grid_cand[0][0].push(cor);
    grid_cand[0][1].push(g[&cor][0]);

    let mut q: VecDeque<(i32, i32)> = VecDeque::new();
    q.push_back((0, 0));
    while !q.is_empty() {
        let (x, y) = q.front().unwrap().to_owned();
        q.pop_front();
        if grid_done[x as usize][y as usize] {
            continue;
        }
        assert!(!grid_cand[x as usize][y as usize].is_empty());
        for d in dirs.iter().filter(|d| is_inbounds(x + d.0, y + d.1)) {
            let (nx, ny) = (x + d.0, y + d.1);
            if is_corner(nx, ny) {}
        }
    }

    grid
}

fn part2(_input: String) -> Option<Solution> {
    None
}
