use std::collections::HashSet;

use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 5,
    input: "src/input/day05.txt",
    name: "Rhythmic Factory",
    p1: part1,
    p2: part2,
};

#[derive(Debug)]
enum Op {
    Append(u64),
    Mult(u64),
    Div(u64),
    Sub(u64, u64),
    Oct,
    Bksp,
}

fn load_ops(s: String) -> Vec<Op> {
    let mut res: Vec<Op> = Vec::new();
    let s: Vec<&str> = s
        .split([' ', '[', ']', '\n'])
        .filter(|x| !x.is_empty())
        .collect();
    for w in s {
        res.push(match w {
            x if x.contains("->") => {
                let a: Vec<&str> = w.split("->").filter(|x| !x.is_empty()).collect();
                assert!(a.len() == 2);
                Op::Sub(a[0].parse().unwrap(), a[1].parse().unwrap())
            }
            x if x.contains("*") => {
                let a = w.replace("*", "");
                Op::Mult(a.parse().unwrap())
            }
            x if x.contains("/") => {
                let a = w.replace("/", "");
                Op::Div(a.parse().unwrap())
            }
            x if x.contains("bksp") => Op::Bksp,
            x if x.contains("oct") => Op::Oct,
            _ => Op::Append(w.parse().unwrap()),
        });
    }
    res
}

fn op_apply(num: u64, op: &Op) -> u64 {
    match op {
        Op::Append(x) => num * 10u64.pow(x.to_string().chars().count() as u32) + x,
        Op::Mult(x) => num * x,
        Op::Div(x) => num / x,
        Op::Sub(x, y) => {
            let s: String = num
                .to_string()
                .chars()
                .map(|c| {
                    if c == (*x as u8 + b'0') as char {
                        (*y as u8 + b'0') as char
                    } else {
                        c
                    }
                })
                .collect();
            s.parse().unwrap()
        }
        Op::Oct => format!("{:o}", num).to_string().parse().unwrap(),
        Op::Bksp => num / 10,
    }
}

fn part1_rec(depth: u8, num: u64, found: &mut HashSet<u64>, ops: &Vec<Op>) {
    found.insert(num);
    if depth == 3 {
        return;
    }

    for op in ops {
        part1_rec(depth + 1, op_apply(num, op), found, ops);
    }
}

fn part1(input: String) -> Option<Solution> {
    let ops = load_ops(input);
    let mut found_set: HashSet<u64> = HashSet::new();
    part1_rec(0, 0, &mut found_set, &ops);
    let mut res = 0;
    for k in found_set {
        res += k;
    }
    Some(Solution::from(res))
}

#[test]
fn part1_ex() {
    let s = String::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
    let r = part1(s).unwrap();
    assert_eq!(r, 4268)
}

fn op_apply_limitted(num: u64, op: &Op) -> u64 {
    let r = op_apply(num, op);
    if r > 9999 {
        return num;
    }
    r
}

fn part2_rec(num: u64, found: &mut HashSet<u64>, ops: &Vec<Op>) {
    if found.get(&num).is_some() {
        return;
    }
    found.insert(num);

    for op in ops {
        part2_rec(op_apply_limitted(num, op), found, ops);
    }
}

fn part2(input: String) -> Option<Solution> {
    let ops = load_ops(input);
    let mut found_set: HashSet<u64> = HashSet::new();
    part2_rec(0, &mut found_set, &ops);
    let mut res = 0;
    for k in found_set {
        res += k;
    }
    Some(Solution::from(res))
}

#[test]
fn part2_ex() {
    let s = String::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
    let r = part2(s).unwrap();
    assert_eq!(r, 35332647)
}
