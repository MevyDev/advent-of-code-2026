use crate::{Day, Solution};
use arrayvec;

pub const DAY: Day = Day {
    d: 9,
    input: "src/input/day09.txt",
    name: "Peaceful Parlor",
    p1: part1,
    p2: part2,
};

#[derive(Debug, Copy, Clone)]
enum Tile {
    Obstructed,
    Broken,
    LeftRight,
    TopDown,
    LeftUp,
    LeftDown,
    RightUp,
    RightDown,
}

#[derive(Copy, Clone, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn flip(self) -> Dir {
        match self {
            Dir::Left => Dir::Right,
            Dir::Down => Dir::Up,
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
        }
    }
}

impl Tile {
    fn from(c: char) -> Option<Tile> {
        match c {
            '#' => Some(Tile::Obstructed),
            '.' => Some(Tile::Broken),
            '-' => Some(Tile::LeftRight),
            '|' => Some(Tile::TopDown),
            'F' => Some(Tile::RightDown),
            'L' => Some(Tile::RightUp),
            '7' => Some(Tile::LeftDown),
            'J' => Some(Tile::LeftUp),
            _ => None,
        }
    }
}

fn tile_grid_get(s: String) -> Vec<Vec<Tile>> {
    s.lines()
        .map(|l| l.trim().chars().map(|c| Tile::from(c).unwrap()).collect())
        .collect()
}

fn tile_can_dir(t: Tile, d: Dir) -> bool {
    match d {
        Dir::Left => match t {
            Tile::LeftUp | Tile::LeftDown | Tile::LeftRight | Tile::Broken => true,
            _ => false,
        },
        Dir::Down => match t {
            Tile::RightDown | Tile::TopDown | Tile::LeftDown | Tile::Broken => true,
            _ => false,
        },
        Dir::Up => match t {
            Tile::LeftUp | Tile::RightUp | Tile::TopDown | Tile::Broken => true,
            _ => false,
        },
        Dir::Right => match t {
            Tile::RightDown | Tile::RightUp | Tile::LeftRight | Tile::Broken => true,
            _ => false,
        },
    }
}

fn tile_does_dir(t: Tile, d: Dir) -> bool {
    match d {
        Dir::Left => match t {
            Tile::LeftUp | Tile::LeftDown | Tile::LeftRight => true,
            _ => false,
        },
        Dir::Down => match t {
            Tile::RightDown | Tile::TopDown | Tile::LeftDown => true,
            _ => false,
        },
        Dir::Up => match t {
            Tile::LeftUp | Tile::RightUp | Tile::TopDown => true,
            _ => false,
        },
        Dir::Right => match t {
            Tile::RightDown | Tile::RightUp | Tile::LeftRight => true,
            _ => false,
        },
    }
}

fn tile_cost(t: Tile) -> i32 {
    match t {
        Tile::TopDown => 2,
        Tile::LeftRight => 3,
        Tile::RightDown => 5,
        Tile::LeftDown => 7,
        Tile::RightUp => 11,
        Tile::LeftUp => 13,
        _ => 0,
    }
}

fn tile_from_dirs(d: [Dir; 2]) -> Tile {
    match (&d[0], &d[1]) {
        (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => Tile::LeftRight,
        (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => Tile::TopDown,
        (Dir::Left, Dir::Up) | (Dir::Up, Dir::Left) => Tile::LeftUp,
        (Dir::Left, Dir::Down) | (Dir::Down, Dir::Left) => Tile::LeftDown,
        (Dir::Right, Dir::Up) | (Dir::Up, Dir::Right) => Tile::RightUp,
        (Dir::Right, Dir::Down) | (Dir::Down, Dir::Right) => Tile::RightDown,
        _ => unreachable!(),
    }
}

fn part1(input: String) -> Option<Solution> {
    let mut grid = tile_grid_get(input);
    let n = grid.len();
    let m = grid[0].len();
    let dirs: [(i32, i32, Dir); 4] = [
        (0, -1, Dir::Left),
        (1, 0, Dir::Down),
        (-1, 0, Dir::Up),
        (0, 1, Dir::Right),
    ];
    let in_bounds = |x: i32, y: i32| x >= 0 && x < n as i32 && y >= 0 && y < m as i32;
    let derive_doers = |grid: &Vec<Vec<Tile>>, x: i32, y: i32| {
        let mut i = 0;
        let mut drs: [Dir; 2] = [Dir::Up, Dir::Up];
        for (nx, ny, d) in dirs
            .iter()
            .filter(|(nx, ny, _)| in_bounds(x + *nx, y + *ny))
        {
            let x = x + nx;
            let y = y + ny;
            let t = grid[x as usize][y as usize];
            if tile_does_dir(t, d.flip()) {
                if i > 1 {
                    return None;
                }
                drs[i] = *d;
                i += 1;
            }
        }
        if i != 2 {
            return None;
        }
        Some(tile_from_dirs(drs))
    };
    let derive = |grid: &Vec<Vec<Tile>>, x: i32, y: i32| {
        if let Some(nt) = derive_doers(grid, x, y) {
            return Some(nt);
        }
        let mut i = 0;
        let mut drs: [Dir; 2] = [Dir::Up, Dir::Up];
        for (nx, ny, d) in dirs
            .iter()
            .filter(|(nx, ny, _)| in_bounds(x + *nx, y + *ny))
        {
            let x = x + nx;
            let y = y + ny;
            let t = grid[x as usize][y as usize];
            if tile_can_dir(t, d.flip()) {
                if i > 1 {
                    return None;
                }
                drs[i] = *d;
                i += 1;
            }
        }
        if i != 2 {
            return None;
        }
        Some(tile_from_dirs(drs))
    };

    loop {
        let mut changed = false;
        for i in 0..n {
            for j in 0..m {
                let t = grid[i][j];
                if let Tile::Broken = t {
                } else {
                    continue;
                }
                if let Some(nt) = derive(&grid, i as i32, j as i32) {
                    grid[i][j] = nt;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut res: i64 = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            let cost = tile_cost(*cell) * (1 + i as i32 + (j as i32 * 1000));
            res += cost as i64;
        }
    }

    Some(Solution::from(res))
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

fn part2(input: String) -> Option<Solution> {
    None
}
