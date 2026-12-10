use crate::{Day, Solution};
use std::collections::HashMap;

pub const DAY: Day = Day {
    d: 7,
    input: "src/input/day07.txt",
    name: "Lava Flows",
    p1: part1,
    p2: part2,
};

struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn add(&mut self, b: Point) {
        self.x += b.x;
        self.y += b.y;
    }
}

fn add(a: Point, b: Point) -> Point {
    return Point {
        x: a.x + b.x,
        y: a.y + b.y,
    };
}

struct At {
    i: u32,
    p: Point,
}

struct Between {
    i: u32,
    a: u32,
    b: u32,
}

struct Shift {
    i: u32,
    o: u32,
    s: Point,
}

enum Spec {
    At(At),
    Between(Between),
    Shift(Shift),
}

fn make_specs(s: String) -> Vec<Spec> {
    todo!();
    // let mut res: Vec<Spec> = Vec::new();
    //
    // for l in s.lines() {
    //     let l = l.trim();
    //     let ws: Box<[&str]> = l
    //         .split([' ', ','])
    //         .filter(|x| !x.is_empty())
    //         .filter(|x| !x.contains("between") && !x.contains("is"))
    //         .filter(|x| !x.contains("from") && !x.contains("and") && !x.contains("at"))
    //         .collect();
    //     res.push(match l {
    //         x if x.contains("at") => Spec::At(At {
    //             i: todo!(),
    //             p: Point {
    //                 x: ws[1].parse().unwrap(),
    //                 y: ws[2].parse().unwrap(),
    //             },
    //         }),
    //         x if x.contains("between") => Spec::Between(Between {
    //             i: todo!(),
    //             a: todo!(),
    //             b: todo!(),
    //         }),
    //         x if x.contains("from") => Spec::Shift(Shift {
    //             i: todo!(),
    //             o: todo!(),
    //             s: Point {
    //                 x: ws[1].parse().unwrap(),
    //                 y: ws[2].parse().unwrap(),
    //             },
    //         }),
    //         _ => unreachable!(),
    //     });
    // }
    //
    // res
}

fn points_find(specs: &Vec<Spec>) -> HashMap<u32, Point> {
    todo!();
    // let mut pnts: HashMap<u32, Point> = HashMap::new();
    // loop {
    //     let len_start = pnts.len();
    //     for spec in specs {
    //         match spec {
    //             Spec::At(x) => {
    //                 pnts.insert(x.i, x.p);
    //             }
    //             Spec::Shift(x) => {
    //                 if !pnts.contains_key(&x.o) {
    //                     continue;
    //                 }
    //                 pnts.insert(x.i, add(pnts[&x.o], x.s));
    //             }
    //             Spec::Between(x) => {
    //                 let a =
    //                 if !pnts.contains_key(a) || !pnts.contains_key(b) {
    //                     continue;
    //                 }
    //                 let p1 = pnts[a];
    //                 let p2 = pnts[b];
    //                 let x1 = i32::max(p1.0, p2.0);
    //                 let x2 = i32::min(p1.0, p2.0);
    //                 let y1 = i32::max(p1.1, p2.1);
    //                 let y2 = i32::min(p1.1, p2.1);
    //                 pnts.insert(p.to_string(), ((x1 + x2) / 2, (y1 + y2) / 2));
    //             }
    //         }
    //     }
    //     if pnts.len() == len_start {
    //         break;
    //     }
    // }
    // pnts
}

fn part1(input: String) -> Option<Solution> {
    None
    // let specs = make_specs(input);
    // let pnts = points_find(&specs);
    // let shovel_pt = pnts["SHOVEL"];
    // let (x, y) = (shovel_pt.0, shovel_pt.1);
    //
    // Some(Solution::from(format!("{x},{y}")))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
    );
    let r: String = match part1(s).unwrap() {
        Solution::Str(s) => s,
        _ => String::from(""),
    };
    assert_eq!(r, "10185,13797");
}

fn part2(_input: String) -> Option<Solution> {
    None
}
