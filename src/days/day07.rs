use crate::{Day, Solution};
use std::collections::HashMap;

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

fn part2(_input: String) -> Option<Solution> {
    None
}
