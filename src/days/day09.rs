use std::collections::VecDeque;

use crate::{Day, Solution};
pub const DAY: Day = Day {
    d: 9,
    input: "src/input/day09.txt",
    name: "Peaceful Parlor",
    p1: part1,
    p2: part2,
};

struct DisjointSetUnion {
    link: Vec<u32>,
    sz: Vec<u32>,
}

impl DisjointSetUnion {
    fn new(n: usize) -> DisjointSetUnion {
        DisjointSetUnion {
            link: (0..n as u32).collect(),
            sz: vec![1; n],
        }
    }

    fn len(&self) -> usize {
        self.link.len()
    }

    fn find(&mut self, a: u32) -> u32 {
        if self.link[a as usize] == a {
            return a;
        }
        self.link[a as usize] = self.find(self.link[a as usize]);
        self.link[a as usize]
    }

    fn merge(&mut self, a: u32, b: u32) {
        let mut a = self.find(a);
        let mut b = self.find(b);
        if a == b {
            return;
        }
        if self.sz[a as usize] < self.sz[b as usize] {
            (a, b) = (b, a);
        }
        self.sz[a as usize] += self.sz[b as usize];
        self.link[b as usize] = a;
    }

    fn same(&mut self, a: u32, b: u32) -> bool {
        self.find(a) == self.find(b)
    }
}

#[derive(Debug, Copy, Clone)]
enum Trace {
    THor = 0,
    TVer = 1,
    Cbl = 2,
    Cbr = 3,
    Ctl = 4,
    Ctr = 5,
}

impl Trace {
    #[allow(unused)]
    fn to_char(self) -> char {
        use Trace::*;
        match self {
            THor => '-',
            TVer => '|',
            Cbl => 'L',
            Cbr => 'J',
            Ctl => 'F',
            Ctr => '7',
        }
    }
    fn from(b: u8) -> Trace {
        use Trace::*;
        match b {
            b'-' => THor,
            b'|' => TVer,
            b'L' => Cbl,
            b'J' => Cbr,
            b'F' => Ctl,
            b'7' => Ctr,
            _ => panic!(),
        }
    }

    fn cost(self) -> i32 {
        use Trace::*;
        match self {
            TVer => 2,
            THor => 3,
            Ctl => 5,
            Ctr => 7,
            Cbl => 11,
            Cbr => 13,
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Dir {
    Left,
    Down,
    Up,
    Right,
}

impl Dir {
    fn offset(self) -> [i32; 2] {
        use Dir::*;
        match self {
            Left => [0, -1],
            Down => [1, 0],
            Up => [-1, 0],
            Right => [0, 1],
        }
    }
    fn flip(self) -> Dir {
        use Dir::*;
        match self {
            Left => Right,
            Down => Up,
            Up => Down,
            Right => Left,
        }
    }

    fn mask(self) -> u8 {
        use Dir::*;
        match self {
            Left => 0b101001,
            Down => 0b110010,
            Up => 0b001110,
            Right => 0b010101,
        }
    }
}

const DIRS: [Dir; 4] = [Dir::Left, Dir::Down, Dir::Up, Dir::Right];

struct Grid {
    is_wall: Vec<Vec<bool>>,
    // nth set bit says it can be nth trace
    opts: Vec<Vec<u8>>,
    n: usize,
    m: usize,
}

impl Grid {
    fn from_str(s: String) -> Grid {
        let is_wall: Vec<Vec<bool>> = s
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.trim().bytes().map(|c| c == b'#').collect())
            .collect();
        let opts: Vec<Vec<u8>> = s
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| {
                l.trim()
                    .bytes()
                    .map(|c| match c {
                        b'#' => 0b0,
                        b'.' => 0b111111,
                        _ => 0b1 << Trace::from(c) as u8,
                    })
                    .collect()
            })
            .collect();
        let n = is_wall.len();
        let m = is_wall[0].len();
        Grid {
            is_wall,
            opts,
            n,
            m,
        }
    }

    fn trace_at(&self, r: usize, c: usize) -> Option<Trace> {
        use Trace::*;
        let o = self.opts[r][c];
        match o {
            _ if o.count_ones() != 1 => None,
            _ if o.trailing_zeros() == 0 => Some(THor),
            _ if o.trailing_zeros() == 1 => Some(TVer),
            _ if o.trailing_zeros() == 2 => Some(Cbl),
            _ if o.trailing_zeros() == 3 => Some(Cbr),
            _ if o.trailing_zeros() == 4 => Some(Ctl),
            _ if o.trailing_zeros() == 5 => Some(Ctr),
            _ => unreachable!(),
        }
    }

    fn in_bounds(&self, r: i32, c: i32) -> bool {
        r >= 0 && r < self.n as i32 && c >= 0 && c < self.m as i32
    }

    fn propagate_cell(&mut self, r: usize, c: usize) -> Result<bool, ()> {
        if self.is_wall[r][c] || self.trace_at(r, c).is_some() {
            return Ok(false);
        }
        let before = self.opts[r][c];
        for d in DIRS {
            let off = d.offset();
            let nr = r as i32 + off[0];
            let nc = c as i32 + off[1];
            if !self.in_bounds(nr, nc) || self.is_wall[nr as usize][nc as usize] {
                self.opts[r][c] &= !d.mask();
                continue;
            }
            let nr = nr as usize;
            let nc = nc as usize;
            let can = self.opts[nr][nc] & d.flip().mask() != 0;
            let must = self.opts[nr][nc] & !d.flip().mask() == 0;
            if must {
                self.opts[r][c] &= d.mask();
            }
            if !can {
                self.opts[r][c] &= !d.mask();
            }
        }
        if self.opts[r][c] == 0 {
            return Err(());
        }
        if self.opts[r][c] != before {
            return Ok(true);
        }
        Ok(false)
    }

    fn propagate_full(&mut self) -> Result<(), ()> {
        loop {
            let mut changed = false;
            for r in 0..self.n {
                for c in 0..self.m {
                    if let Ok(b) = self.propagate_cell(r, c) {
                        changed |= b;
                    } else {
                        return Err(());
                    }
                }
            }
            if !changed {
                return Ok(());
            }
        }
    }

    #[allow(unused)]
    fn debug(&self) -> String {
        let mut res = String::default();
        for (r, row) in self.opts.iter().enumerate() {
            for (c, _) in row.iter().enumerate() {
                if self.is_wall[r][c] {
                    res.push('#');
                } else if let Some(t) = self.trace_at(r, c) {
                    res.push(t.to_char());
                } else {
                    res.push('.');
                }
            }
            res.push('\n');
        }
        res
    }

    fn cost(&self) -> i64 {
        let mut res: i64 = 0;
        for (i, row) in self.opts.iter().enumerate() {
            for (j, _) in row.iter().enumerate() {
                let t = self.trace_at(i, j);
                if let Some(t) = t {
                    let cost = t.cost() * (1 + i as i32 + (j as i32 * 1000));
                    res += cost as i64;
                }
            }
        }
        res
    }
}

fn part1(input: String) -> Option<Solution> {
    let mut grid = Grid::from_str(input);

    let mut to_propagate: VecDeque<(u16, u16)> = VecDeque::new();
    for (r, row) in grid.opts.iter().enumerate() {
        to_propagate.extend(row.iter().enumerate().map(|(c, _)| (r as u16, c as u16)));
    }
    while let Some((r, c)) = to_propagate.pop_front() {
        let prop = grid.propagate_cell(r as usize, c as usize);
        if let Ok(b) = prop {
            if !b {
                continue;
            }
            for d in DIRS {
                let off = d.offset();
                let nr = r as i32 + off[0];
                let nc = c as i32 + off[1];
                if !grid.in_bounds(nr, nc) {
                    continue;
                }
                to_propagate.push_back((nr as u16, nc as u16));
            }
        } else {
            panic!("Option with 0 bitmask");
        }
    }
    // eprint!("{}", grid.debug());

    Some(Solution::from(grid.cost()))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "...#..
......
F...F.
L..7..
......
...#..",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 290521);
    let s = String::from(
        "F-7
|#|
L-J",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 50104);
    let s = String::from(
        "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    );
    let r = part1(s).unwrap();
    assert_eq!(r, 1853455);
}

fn part2(_input: String) -> Option<Solution> {
    None
}
