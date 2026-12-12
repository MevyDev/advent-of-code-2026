use std::collections::{HashSet, VecDeque};

use crate::{Day, Solution};
use rustc_hash::FxHashSet;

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

struct Grid {
    is_walkable: Vec<bool>,
    is_exit: Vec<bool>,
    robots: Vec<[u16; 2]>,
    width: u16,
    height: u16,
}

impl Grid {
    fn new() -> Grid {
        Grid{
            is_walkable: Vec::new(),
            is_exit: Vec::new(),
            robots: Vec::new(),
            width: 0,
            height: 0,
        }
    }

    fn idx(&self, r: u16, c: u16) -> u16 {
        r*self.width + c
    }
}

fn get_grid(s: &str) -> Grid {
    let mut res = Grid::new();
    for l in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if res.width == 0 {
            res.width = l.len() as u16;
        }
        assert_eq!(res.width, l.len() as u16);
        res.is_exit.extend(l.bytes().map(|b| b == b'S'));
        res.is_walkable.extend(l.bytes().map(|b| b != b'#'));
        res.robots.extend(l.bytes().enumerate().filter(|(_, b)| *b == b'@').map(|(i, _)| [res.height, i as u16]));
        res.height += 1;
    }
    res
}

fn bfs(g: &Grid, s: [u16; 2]) -> Option<([u16; 2], u32)> {
    let mut vis: Vec<bool> = vec![false; g.is_walkable.len()];
    let mut q: VecDeque<([u16; 2], u32)> = VecDeque::new();
    q.push_back((s, 0));
    while !q.is_empty() {
        let ([r, c], d) = q.pop_front().unwrap();
        let i: usize = g.idx(r, c) as usize;

        if !g.is_walkable[i] {
            continue;
        } else if g.is_exit[i] {
            return Some(([r, c], d));
        }

        if vis[i] { continue; }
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
        let c = bfs(&g, *robot).unwrap();
        res += c.1 as u64;
    }

    res
}

fn part1(input: String) -> Option<Solution> {
    let graph_strings: Vec<&str> = input.split("\n\n").filter(|g| !g.is_empty()).collect();

    let mut res: u64 = 1;
    for gs in graph_strings {
        res *= solve_grid(&get_grid(gs));
    }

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

fn part2_bfs(g: &Grid) -> Option<u32> {

    type State = [u16; MAX_K];
    let k = g.robots.len();

    let is_goal = |s: &State| {
        for i in s[..k].iter() {
            if !g.is_exit[*i as usize] {return false;}
        }
        true
    };

    let mut rc_table: Vec<(u16, u16)> = vec![(0, 0); g.is_walkable.len()];
    for i in 0..g.is_walkable.len() as u16 {
        rc_table[i as usize] = (i/g.width, i%g.width);
    }

    let step = |s: &State, di: usize| {
        let (dr, dc) = (DR[di], DC[di]);
        let mut ns: State = [0; MAX_K];
        for i in 0..k {
            let (r, c) = rc_table[s[i] as usize];
            let nr: u16 = (r as i16).wrapping_add(dr as i16) as u16;
            let nc: u16 = (c as i16).wrapping_add(dc as i16) as u16;
            let t = g.idx(nr, nc);
            ns[i] = if g.is_walkable[t as usize] {t} else {s[i]};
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
    while !q.is_empty() {
        let (s, d) = q.pop_front().unwrap();
        for i in 0..4 {
            let ns = step(&s, i);
            if vis.insert(ns) {
                if is_goal(&ns) {
                    return Some(d+1);
                }
                q.push_back((ns, d+1));
            }
        }
    }

    None
}

fn part2(input: String) -> Option<Solution> {
    let graph_strings: Vec<&str> = input.split("\n\n").filter(|g| !g.is_empty()).collect();

    let mut res: u64 = 1;
    for g in graph_strings {
        let g = get_grid(g);

        res *= part2_bfs(&g).unwrap() as u64;
    }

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
