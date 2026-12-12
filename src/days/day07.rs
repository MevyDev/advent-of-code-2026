use crate::{Day, Solution};
use std::collections::{HashMap, HashSet};
use z3;
use z3::ast::Real;

pub const DAY: Day = Day {
    d: 7,
    input: "src/input/day07.txt",
    name: "Lava Flows",
    p1: part1,
    p2: part2,
};

enum Spec {
    At(String, i32, i32),
    Between(String, String, String),
    Shift(String, i32, i32, String),
}

fn make_specs(s: String) -> Vec<Spec> {
    let mut res: Vec<Spec> = Vec::new();

    for l in s.lines() {
        let l = l.trim().replace("is", "").replace("between", "");
        let ws: Box<[&str]> = l.split([' ', ',']).filter(|x| !x.is_empty()).collect();
        let root: String = ws[0].to_string();
        if l.contains("and") {
            assert!(ws.len() == 4);
            res.push(Spec::Between(root, ws[1].to_string(), ws[3].to_string()));
        } else if l.contains("from") {
            assert!(ws.len() == 5);
            res.push(Spec::Shift(
                root,
                ws[1].parse().unwrap(),
                ws[2].parse().unwrap(),
                ws[4].to_string(),
            ));
        } else if l.contains("at") {
            assert!(ws.len() == 4);
            res.push(Spec::At(
                root,
                ws[2].parse().unwrap(),
                ws[3].parse().unwrap(),
            ));
        }
    }

    res
}

fn points_find(specs: &Vec<Spec>) -> HashMap<String, (i32, i32)> {
    let mut pnts: HashMap<String, (i32, i32)> = HashMap::new();
    loop {
        for spec in specs {
            match spec {
                Spec::At(p, x, y) => {
                    pnts.insert(p.to_string(), (*x, *y));
                }
                Spec::Shift(p, dx, dy, from) => {
                    if !pnts.contains_key(from) {
                        continue;
                    }
                    let x = pnts[from].0 + *dx;
                    let y = pnts[from].1 + *dy;
                    pnts.insert(p.to_string(), (x, y));
                }
                Spec::Between(p, a, b) => {
                    if !pnts.contains_key(a) || !pnts.contains_key(b) {
                        continue;
                    }
                    let p1 = pnts[a];
                    let p2 = pnts[b];
                    let x1 = i32::max(p1.0, p2.0);
                    let x2 = i32::min(p1.0, p2.0);
                    let y1 = i32::max(p1.1, p2.1);
                    let y2 = i32::min(p1.1, p2.1);
                    pnts.insert(p.to_string(), ((x1 + x2) / 2, (y1 + y2) / 2));
                }
            }
        }
        if pnts.contains_key("SHOVEL") {
            break;
        }
    }
    pnts
}

fn part1(input: String) -> Option<Solution> {
    let specs = make_specs(input);
    let pnts = points_find(&specs);
    let shovel_pt = pnts["SHOVEL"];
    let (x, y) = (shovel_pt.0, shovel_pt.1);

    Some(Solution::from(format!("{x},{y}")))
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

#[derive(Clone, Debug)]
struct Point {
    x: Real,
    y: Real,
}

impl Point {
    fn new(name: &str) -> Point {
        Point {
            x: Real::new_const(format!("{name}_x")),
            y: Real::new_const(format!("{name}_y")),
        }
    }
}

fn part2(input: String) -> Option<Solution> {
    let specs = make_specs(input);

    let mut all_points: HashSet<String> = HashSet::new();
    for spec in &specs {
        match spec {
            Spec::Between(a, b, c) => {
                all_points.insert(a.clone());
                all_points.insert(b.clone());
                all_points.insert(c.clone());
            }
            Spec::At(a, _, _) => _ = all_points.insert(a.clone()),
            Spec::Shift(a, _, _, b) => {
                all_points.insert(a.clone());
                all_points.insert(b.clone());
            }
        }
    }

    let mut points: HashMap<String, Point> = HashMap::new();
    for ps in all_points {
        let p = Point::new(&ps);
        points.insert(ps, p);
    }

    let s = z3::Solver::new();

    for spec in specs {
        match spec {
            Spec::At(p, x, y) => {
                let p = &points[&p];
                s.assert(p.x.eq(Real::from_rational(x as i64, 1)));
                s.assert(p.y.eq(Real::from_rational(y as i64, 1)));
            }
            Spec::Shift(p1, x, y, p2) => {
                let p1 = &points[&p1];
                let p2 = &points[&p2];
                s.assert(p1.x.eq(&p2.x + Real::from_rational(x as i64, 1)));
                s.assert(p1.y.eq(&p2.y + Real::from_rational(y as i64, 1)));
            }
            Spec::Between(p1, p2, p3) => {
                let p1 = &points[&p1];
                let p2 = &points[&p2];
                let p3 = &points[&p3];
                let two = z3::ast::Real::from_rational(2, 1);
                s.assert((&p1.x * &two).eq(&p2.x + &p3.x));
                s.assert((&p1.y * &two).eq(&p2.y + &p3.y));
            }
        }
    }

    if s.check() == z3::SatResult::Sat {
        let m = s.get_model().unwrap();
        let x = m
            .eval(&points["X"].x, true)
            .unwrap()
            .as_rational()
            .unwrap()
            .0;
        let y = m
            .eval(&points["X"].y, true)
            .unwrap()
            .as_rational()
            .unwrap()
            .0;
        return Some(Solution::from(format!("{x},{y}")));
    }

    None
}
