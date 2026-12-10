use std::ops::Index;

use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 8,
    input: "src/input/day08.txt",
    name: "Word Pass",
    p1: part1,
    p2: part2,
};

struct Spec {
    s: String,
    i: u64,
    len: u64,
}

impl Spec {
    fn len(&self) -> u64 {
        self.s.len() as u64
    }
}

fn parse_input(s: String) -> Spec {
    let mut lines = s.lines().filter(|x| !x.is_empty());
    let s = lines
        .next()
        .unwrap()
        .replace("Seed:", "")
        .trim()
        .to_string();
    let i: u64 = lines
        .next()
        .unwrap()
        .replace("Password start:", "")
        .trim()
        .parse()
        .unwrap();
    let i = i - 1;
    let len: u64 = lines
        .next()
        .unwrap()
        .replace("Password length:", "")
        .trim()
        .parse()
        .unwrap();
    assert!(lines.next().is_none());
    Spec { s, i, len }
}

fn solve_spec_naive(s: &Spec) -> String {
    let mut res = String::new();
    for i in s.i..s.i + s.len {
        res.push(get_char_at(s, i));
    }
    res
}

fn part1(input: String) -> Option<Solution> {
    let spec = parse_input(input);

    Some(Solution::from(solve_spec_naive(&spec)))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "Seed: abcde
Password start: 60
Password length: 8",
    );
    let r: String = match part1(s).unwrap() {
        Solution::Str(s) => s,
        _ => String::from(""),
    };
    assert_eq!(r, "dceacbed");
}

fn nth_block(s: &Spec, i: u64) -> (u64, u64) {
    let len = s.len();
    if len > i {
        return (0, 0);
    }
    let k = i - len;
    let r = (8 * k + 1).isqrt();
    let n = r.div_ceil(2);
    (n, len + (n * (n - 1) / 2))
}

fn get_char_at(s: &Spec, i: u64) -> char {
    let (n, j) = nth_block(s, i);
    if n == 0 {
        return s.s.chars().nth(i as usize).unwrap();
    }
    let shift = n - (i - j + 1);

    get_char_at(s, n + shift - 1)
}

fn solve_spec(s: &Spec) -> String {
    let mut res = String::new();
    for i in s.i..s.i + s.len {
        res.push(get_char_at(s, i));
    }
    res
}

fn part2(input: String) -> Option<Solution> {
    let mut spec = parse_input(input);
    spec.i += 100_000_000_000_000;

    Some(Solution::from(solve_spec(&spec)))
}

#[test]
fn part2_ex() {
    let s = String::from(
        "Seed: abcde
Password start: 60
Password length: 8",
    );
    let r: String = match part1(s).unwrap() {
        Solution::Str(s) => s,
        _ => String::from(""),
    };
    assert_eq!(r, "edebcaac");
}
