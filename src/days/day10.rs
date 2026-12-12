use std::collections::VecDeque;

use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 10,
    input: "src/input/day10.txt",
    name: "Icy Expanse",
    p1: part1,
    p2: part2,
};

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

    fn idx(&self, r: u16, c: u16) -> usize {
        (r*self.width + c) as usize
    }
}

fn get_graph(s: &str) -> Grid {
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
        let i: usize = g.idx(r, c);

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

fn solve_graph(s: &str) -> u64 {
    let g = get_graph(s);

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
        res *= solve_graph(gs);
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

fn part2(_input: String) -> Option<Solution> {
    None
}
