use arrayvec::ArrayVec;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
    mem::swap,
};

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

fn bfs(g: &HashMap<i32, Vec<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut q: VecDeque<(i32, i32)> = VecDeque::new();
    q.push_back((start, 0));
    let mut dist: HashMap<i32, i32> = HashMap::new();
    while !q.is_empty() {
        let cv = q.front().unwrap().0;
        let d = q.front().unwrap().1;
        q.pop_front();
        if dist.contains_key(&cv) {
            continue;
        }
        dist.insert(cv, d);
        for nv in &g[&cv] {
            q.push_back((*nv, d + 1));
        }
    }

    dist
}

fn grid_from_graph(g: HashMap<i32, Vec<i32>>) -> Vec<Vec<i32>> {
    let n = usize::isqrt(g.len());
    assert_eq!(n * n, g.len());
    let mut res: Vec<Vec<i32>> = vec![vec![-1; n]; n];

    let corners = graph_find_corners(&g);

    let ca = corners[0];
    let da = bfs(&g, ca);
    let cb = if da[&corners[1]] == (n - 1) as i32 {
        corners[1]
    } else {
        corners[2]
    };
    let db = bfs(&g, cb);

    for k in g.keys() {
        let r = (da[k] + db[k] - n as i32 + 1) as usize / 2;
        let c = (da[k] - db[k] + n as i32 - 1) as usize / 2;

        res[r][c] = *k;
    }

    res
}

fn grid_check(g: &[Vec<i32>]) -> Option<String> {
    let mut p1 = (-1, -1);
    let mut p2 = (-1, -1);
    let mut p3 = (-1, -1);
    let mut p2026 = (-1, -1);
    for (i, r) in g.iter().enumerate() {
        for (j, cell) in r.iter().enumerate() {
            let x = j as i32;
            let y = (g.len() - 1 - i) as i32;
            match cell {
                1 => p1 = (x, y),
                2 => p2 = (x, y),
                3 => p3 = (x, y),
                2026 => p2026 = (x, y),
                _ => continue,
            }
        }
    }

    let mx = 47 - p1.0;
    let my = 30 - p1.1;
    if (p2.0 + mx, p2.1 + my) == (29, 59) && (p3.0 + mx, p3.1 + my) == (56, 35) {
        return Some(format!("{},{}", p2026.0 + mx, p2026.1 + my));
    }

    None
}

fn grid_flip(g: &mut [Vec<i32>]) {
    for ri in 0..g.len() / 2 {
        for ci in 0..g[ri].len() {
            let ori = g.len() - 1 - ri;
            let tmp = g[ri][ci];
            g[ri][ci] = g[ori][ci];
            g[ori][ci] = tmp;
        }
    }
}

fn grid_rotate(g: &mut [Vec<i32>]) {
    let n = g.len();
    for i in 0..n {
        for j in (i + 1)..n {
            let tmp: i32 = g[i][j];
            g[i][j] = g[j][i];
            g[j][i] = tmp;
        }
    }
    // 2. reverse each row
    for row in g.iter_mut() {
        row.reverse();
    }
}

fn part2(input: String) -> Option<Solution> {
    let g = graph_from_input(input);
    let mut g = grid_from_graph(g);

    for _ in 0..4 {
        if let Some(sol) = grid_check(&g) {
            return Some(Solution::from(sol));
        }
        grid_rotate(&mut g);
    }
    grid_flip(&mut g);
    for _ in 0..4 {
        if let Some(sol) = grid_check(&g) {
            return Some(Solution::from(sol));
        }
        grid_rotate(&mut g);
    }

    None
}
