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


#[derive(Copy, Clone, Eq, PartialEq)]
enum Tile {
    Path,
    Wall,
    Robot,
    End,
}

impl Tile {
    fn from(b: u8) -> Tile {
        match b {
            b'#' => Tile::Wall,
            b'.' => Tile::Path,
            b'@' => Tile::Robot,
            b'S' => Tile::End,
            _ => panic!("Unexpected tile byte {}", b),
        }
    }
}

struct Grid {
    tiles: Vec<Tile>,
    width: u16,
    height: u16,
}

fn get_graph(s: &str) -> Grid {
    let mut res = Grid{
        tiles: Vec::new(),
        width: 0,
        height: 0,
    };
    for l in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if res.width == 0 {
            res.width = l.len() as u16;
        }
        assert_eq!(res.width, l.len() as u16);
        res.tiles.extend(l.bytes().map(Tile::from));
    }
    res.height = res.tiles.len() as u16;
    res
}

fn bfs(g: &Grid, s: [u16; 2]) -> Option<([u16; 2], u32)> {
    let mut vis: Vec<bool> = vec![false; g.tiles.len()];
    let mut q: VecDeque<([u16; 2], u32)> = VecDeque::new();
    q.push_back((s, 0));
    while !q.is_empty() {
        let ([r, c], d) = q.pop_front().unwrap();
        let i: usize = (r*g.width + c) as usize;

        if vis[i] { continue; }
        vis[i] = true;

        match g.tiles[i] {
            Tile::Wall => continue,
            Tile::End => return Some(([r, c], d)),
            _ => {}
        }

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

    let mut robots: Vec<[u16; 2]> = Vec::new();
    for (i, tile) in g.tiles.iter().enumerate() {
        if *tile == Tile::Robot {
            robots.push([i as u16/g.width, i as u16 % g.width]);
        }
    }

    let mut res: u64 = 0;
    for robot in robots {
        let c = bfs(&g, robot).unwrap();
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
