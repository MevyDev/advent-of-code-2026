use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use crate::{Day, Solution};
use rustc_hash::{FxHashMap, FxHashSet};

pub const DAY: Day = Day {
    d: 10,
    input: "src/input/day10.txt",
    name: "Icy Expanse",
    p1: part1,
    p2: part2,
};

pub const MAX_K: usize = 12;

pub const DR: [i8; 4] = [0, 1, 0, -1];
pub const DC: [i8; 4] = [1, 0, -1, 0];

#[derive(Default)]
struct Grid {
    is_walkable: Vec<bool>,
    is_exit: Vec<bool>,
    robots: Vec<[u16; 2]>,
    width: u16,
    height: u16,
}

impl Grid {
    fn idx(&self, r: u16, c: u16) -> u16 {
        r * self.width + c
    }
}

fn get_grid(s: &str) -> Grid {
    let mut res = Grid::default();
    for l in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if res.width == 0 {
            res.width = l.len() as u16;
        }
        assert_eq!(res.width, l.len() as u16);
        res.is_exit.extend(l.bytes().map(|b| b == b'S'));
        res.is_walkable.extend(l.bytes().map(|b| b != b'#'));
        res.robots.extend(
            l.bytes()
                .enumerate()
                .filter(|(_, b)| *b == b'@')
                .map(|(i, _)| [res.height, i as u16]),
        );
        res.height += 1;
    }
    res
}

fn bfs(g: &Grid, s: [u16; 2]) -> Option<([u16; 2], u32)> {
    let mut vis: Vec<bool> = vec![false; g.is_walkable.len()];
    let mut q: VecDeque<([u16; 2], u32)> = VecDeque::new();
    q.push_back((s, 0));
    while let Some(([r, c], d)) = q.pop_front() {
        let i: usize = g.idx(r, c) as usize;

        if !g.is_walkable[i] {
            continue;
        } else if g.is_exit[i] {
            return Some(([r, c], d));
        }

        if vis[i] {
            continue;
        }
        vis[i] = true;

        for (dr, dc) in DR.iter().zip(DC.iter()) {
            let nr: u16 = (r as i16).wrapping_add(*dr as i16) as u16;
            let nc: u16 = (c as i16).wrapping_add(*dc as i16) as u16;
            if (nr >= g.height) | (nc >= g.width) {
                continue;
            }
            q.push_back(([nr, nc], d + 1));
        }
    }

    None
}

fn solve_grid(g: &Grid) -> u64 {
    let mut res: u64 = 0;
    for robot in &g.robots {
        let c = bfs(g, *robot).unwrap();
        res += c.1 as u64;
    }

    res
}

fn part1(input: String) -> Option<Solution> {
    let graph_strings: Vec<&str> = input.split("\n\n").filter(|g| !g.is_empty()).collect();

    let res: u64 = graph_strings
        .iter()
        .map(|s| get_grid(s))
        .map(|g| solve_grid(&g))
        .product();

    Some(Solution::from(res))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 48384);
}

#[allow(unused)]
fn part2_bfs(g: &Grid) -> Option<u32> {
    type State = [u16; MAX_K];
    let k = g.robots.len();

    let is_goal = |s: &State| s.iter().take(k).all(|&p| g.is_exit[p as usize]);

    let mut rc_table: Vec<(u16, u16)> = vec![(0, 0); g.is_walkable.len()];
    for i in 0..g.is_walkable.len() as u16 {
        rc_table[i as usize] = (i / g.width, i % g.width);
    }

    let step = |s: &State, di: usize| {
        let (dr, dc) = (DR[di], DC[di]);
        let mut ns: State = [0; MAX_K];
        for i in 0..k {
            let (r, c) = rc_table[s[i] as usize];
            let nr: u16 = (r as i16).wrapping_add(dr as i16) as u16;
            let nc: u16 = (c as i16).wrapping_add(dc as i16) as u16;
            let t = g.idx(nr, nc);
            ns[i] = if g.is_walkable[t as usize] { t } else { s[i] };
        }
        ns
    };

    let mut start_state: State = [0; MAX_K];
    for (i, r) in g.robots.iter().enumerate() {
        start_state[i] = g.idx(r[0], r[1]);
    }

    if is_goal(&start_state) {
        return Some(0);
    }

    let mut vis: FxHashSet<State> = FxHashSet::default();
    vis.insert(start_state);
    let mut q: VecDeque<(State, u32)> = VecDeque::new();
    q.push_back((start_state, 0));
    while let Some((s, d)) = q.pop_front() {
        for i in 0..4 {
            let ns = step(&s, i);
            if vis.insert(ns) {
                if is_goal(&ns) {
                    return Some(d + 1);
                }
                q.push_back((ns, d + 1));
            }
        }
    }

    None
}

fn distance_grid(g: &Grid) -> Vec<u16> {
    let mut res = vec![0u16; g.is_walkable.len()];
    let mut vis = vec![false; g.is_walkable.len()];

    let exits: Vec<u16> = g
        .is_exit
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i as u16)
        .collect();

    let mut q: VecDeque<([u16; 2], u16)> = VecDeque::new();
    for e in exits {
        q.push_back(([e / g.width, e % g.width], 0));
    }
    while let Some(([r, c], d)) = q.pop_front() {
        let i: usize = g.idx(r, c) as usize;

        if !g.is_walkable[i] || vis[i] {
            continue;
        }
        vis[i] = true;
        res[i] = d;

        for (dr, dc) in DR.iter().zip(DC.iter()) {
            let nr: u16 = (r as i16).wrapping_add(*dr as i16) as u16;
            let nc: u16 = (c as i16).wrapping_add(*dc as i16) as u16;
            if (nr >= g.height) | (nc >= g.width) {
                continue;
            }
            q.push_back(([nr, nc], d + 1));
        }
    }

    res
}

#[allow(unused)]
fn part2_astar(g: &Grid) -> Option<u32> {
    type State = [u16; MAX_K];
    let k = g.robots.len();

    let is_goal = |s: &State| s.iter().take(k).all(|&p| g.is_exit[p as usize]);

    let mut rc_table: Vec<(u16, u16)> = vec![(0, 0); g.is_walkable.len()];
    for i in 0..g.is_walkable.len() as u16 {
        rc_table[i as usize] = (i / g.width, i % g.width);
    }

    let step = |s: &State, di: usize| {
        let (dr, dc) = (DR[di], DC[di]);
        let mut ns: State = [0; MAX_K];
        for i in 0..k {
            let (r, c) = rc_table[s[i] as usize];
            let nr: u16 = (r as i16).wrapping_add(dr as i16) as u16;
            let nc: u16 = (c as i16).wrapping_add(dc as i16) as u16;
            let t = g.idx(nr, nc);
            ns[i] = if g.is_walkable[t as usize] { t } else { s[i] };
        }
        ns
    };

    let dist_grid = distance_grid(g);

    let astar_dist = |s: &State| {
        let mut res = dist_grid[s[0] as usize];
        for ri in s[1..k].iter() {
            res = res.max(dist_grid[*ri as usize]);
        }
        res
    };

    let mut start_state: State = [0; MAX_K];
    for (i, r) in g.robots.iter().enumerate() {
        start_state[i] = g.idx(r[0], r[1]);
    }

    if is_goal(&start_state) {
        return Some(0);
    }

    let mut best: FxHashMap<State, u32> = FxHashMap::default();
    best.insert(start_state, 0);
    let mut q: BinaryHeap<(Reverse<u32>, State, u32)> = BinaryHeap::new();
    q.push((Reverse(0), start_state, 0));
    while let Some((_, s, t)) = q.pop() {
        if best[&s] < t {
            continue;
        }
        if is_goal(&s) {
            return Some(t);
        }
        for i in 0..4 {
            let ns = step(&s, i);
            let nt = t + 1;
            if best.get(&ns).is_none_or(|&b| nt < b) {
                best.insert(ns, nt);
                let nd = astar_dist(&ns) as u32;
                q.push((Reverse(nt + nd), ns, nt));
            }
        }
    }

    None
}

fn part2(input: String) -> Option<Solution> {
    let graph_strings: Vec<&str> = input.split("\n\n").filter(|g| !g.is_empty()).collect();

    let res: u64 = graph_strings
        .par_iter()
        .map(|s| get_grid(s))
        .map(|g| part2_astar(&g).unwrap() as u64)
        .product();

    Some(Solution::from(res))
}
#[test]
fn part2_ex() {
    let s = String::from(
        "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
    );
    let r = part2(s).unwrap();
    assert_eq!(r, 11424);
}
