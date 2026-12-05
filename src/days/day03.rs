use crate::{Day, Solution};
use std::cmp::min;

pub const DAY: Day = Day {
    d: 3,
    input: "input/day03.txt",
    name: "Foggy Forest",
    p1: part1,
    p2: part2,
};

fn part1(input: String) -> Option<Solution> {
    let grid: Vec<Vec<char>> = input.lines().map(|x| x.trim().chars().collect()).collect();
    let n = grid.len();
    let m = grid[0].len();
    let mut res = 0;
    for x1 in 0..n {
        for y1 in 0..m {
            if grid[x1][y1] != '#' {
                continue;
            }
            let mut x2 = x1 + 1;
            let mut y2 = y1 + 1;
            while x2 < n && y2 < m {
                if grid[x2][y2] != '#' || grid[x1][y2] != '#' || grid[x2][y1] != '#' {
                    x2 += 1;
                    y2 += 1;
                    continue;
                }
                res += 1;
                x2 += 1;
                y2 += 1;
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
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|x| x.trim().chars().map(|x| x == '#').collect())
        .collect();
    let n = grid.len();
    let m = grid[0].len();
    let mut res = 0;
    for x1 in 0..n {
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
                        res += 1;
                    }
                }
            }
        }
    }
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
