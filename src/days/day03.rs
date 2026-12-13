use rayon::prelude::*;

use crate::{Day, Solution};
use std::cmp::min;

pub const DAY: Day = Day {
    d: 3,
    input: "src/input/day03.txt",
    name: "Foggy Forest",
    p1: part1,
    p2: part2,
};

fn grid_parse(s: String) -> Vec<Vec<bool>> {
    s.lines()
        .map(|x| x.trim().chars().map(|x| x == '#').collect())
        .collect()
}

fn part1(input: String) -> Option<Solution> {
    let grid = grid_parse(input);
    let n = grid.len();
    let m = grid[0].len();
    let mut res = 0;
    for x1 in 0..n {
        for y1 in 0..m {
            if !grid[x1][y1] {
                continue;
            }
            for sz in 1..min(n - x1, m - y1) {
                let x2 = x1 + sz;
                let y2 = y1 + sz;
                if grid[x2][y1] && grid[x2][y2] && grid[x1][y2] {
                    res += 1;
                }
            }
        }
    }
    Some(Solution::from(res))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "#...#
.....
.....
.....
#...#",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 1);

    let s = String::from(
        "#.###
.##.#
##.##
.#.#.
.##.#",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 1);

    let s = String::from(
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 2);

    let s = String::from(
        "#.#.#
.....
#.#.#
.....
#.#.#",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 5);

    let s = String::from(
        "#####
#####
#####
#####
#####",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 30);
}

fn part2(input: String) -> Option<Solution> {
    let grid = grid_parse(input);
    let n = grid.len();
    let m = grid[0].len();
    let res: u64 = (0..n)
        .into_par_iter()
        .map(|x1| {
            let mut cnt = 0;
            for y1 in 0..m {
                for sz in 1..min(n - x1, m - y1) {
                    let x2 = x1 + sz;
                    let y2 = y1 + sz;
                    for shft in 0..sz {
                        if grid[x1 + shft][y1]
                            && grid[x2][y1 + shft]
                            && grid[x2 - shft][y2]
                            && grid[x1][y2 - shft]
                        {
                            cnt += 1;
                        }
                    }
                }
            }
            cnt
        })
        .sum();
    Some(Solution::from(res))
}

#[test]
fn part2_ex() {
    let s = String::from(
        "#.###
.##.#
##.##
.#.#.
.##.#",
    );
    let r = part2(s).unwrap();
    assert_eq!(r, 5);

    let s = String::from(
        "#######
#######
#######
#######
#######
#######
#######",
    );
    let r = part2(s).unwrap();
    assert_eq!(r, 196);
}
