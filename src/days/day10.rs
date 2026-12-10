use std::collections::{HashSet, VecDeque};

use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 10,
    input: "src/input/day10.txt",
    name: "Icy Expanse",
    p1: part1,
    p2: part2,
};

pub const DIRS: [[i32; 2]; 4] = [[-1, 0], [0, -1], [0, 1], [1, 0]];

#[derive(Copy, Clone, Eq, PartialEq)]
enum Tile {
    Path,
    Wall,
    Start,
    End,
}

impl Tile {
    fn from(b: u8) -> Tile {
        match b {
            b'#' => Tile::Wall,
            b'.' => Tile::Path,
            b'S' => Tile::Start,
            b'@' => Tile::End,
            _ => unreachable!(),
        }
    }
}

fn get_graph(s: &str) -> Vec<Vec<Tile>> {
    let res: Vec<Vec<Tile>> = s
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.trim().bytes().map(Tile::from).collect())
        .collect();
    for r in &res {
        assert_eq!(r.len(), res[0].len());
    }
    res
}

fn bfs(g: &[Vec<Tile>], s: [i32; 2]) -> ([i32; 2], i32) {
    let n = g.len();
    let m = g[0].len();

    let in_bounds = |x: i32, y: i32| x >= 0 && x < n as i32 && y >= 0 && y < m as i32;

    let mut q: VecDeque<([i32; 2], i32)> = VecDeque::new();
    q.push_back((s, 0));

    let mut vis: HashSet<[i32; 2]> = HashSet::new();
    while !q.is_empty() {
        let ([x, y], d) = *q.front().unwrap();
        q.pop_front();

        let t = g[x as usize][y as usize];
        match t {
            Tile::Wall => {
                continue;
            }
            Tile::End => {
                return ([x, y], d);
            }
            _ => {}
        }
        if vis.contains(&[x, y]) {
            continue;
        }
        vis.insert([x, y]);

        for [dx, dy] in DIRS.iter() {
            let nx = x + dx;
            let ny = y + dy;
            if !in_bounds(nx, ny) {
                continue;
            }
            q.push_back(([nx, ny], d + 1));
        }
    }

    ([-1, -1], 0)
}

fn solve_graph(s: &str) -> i64 {
    let g = get_graph(s);

    let mut starts: Vec<[i32; 2]> = Vec::new();
    for (x, row) in g.iter().enumerate() {
        for (y, cell) in row.iter().enumerate() {
            if *cell == Tile::Start {
                starts.push([x as i32, y as i32]);
            }
        }
    }

    let mut res: i64 = 0;
    for s in starts {
        let c = bfs(&g, s);
        assert!(c.0[0] != -1);
        res += c.1 as i64;
    }

    res
}

fn part1(input: String) -> Option<Solution> {
    let graph_strings: Vec<&str> = input.split("\n\n").filter(|g| !g.is_empty()).collect();

    let mut res: i64 = 1;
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
