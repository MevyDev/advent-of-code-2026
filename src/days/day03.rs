use crate::{Day, Solution};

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

fn part2(_input: String) -> Option<Solution> {
    return None;
}
