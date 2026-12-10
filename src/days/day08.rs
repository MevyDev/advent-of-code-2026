use std::ops::Index;

use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 8,
    input: "input/day08.txt",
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

fn part1(input: String) -> Option<Solution> {
    let mut spec = parse_input(input);

    let mut res = String::new();
    for i in spec.i..spec.i + spec.len {
        res.push(get_char_at(&spec, i));
    }

    Some(Solution::from(res))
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

// TODO: make this faster
fn nth_block(s: &Spec, i: u64) -> (u64, u64) {
    let mut n: u64 = 0;
    let mut m: u64 = s.len();
    if m > i {
        return (0, 0);
    }
    while m <= i {
        n += 1;
        m += n;
    }
    (n, m - n)
}

fn get_char_at(s: &Spec, i: u64) -> char {
    let (n, j) = nth_block(s, i);
    if n == 0 {
        return s.s.chars().nth(i as usize).unwrap();
    }
    let shift = n - (i - j + 1);

    get_char_at(s, n + shift - 1)
}

fn part2(input: String) -> Option<Solution> {
    let mut spec = parse_input(input);
    spec.i += 100_000_000_000_000;

    let mut res = String::new();
    for i in spec.i..spec.i + spec.len {
        res.push(get_char_at(&spec, i));
    }

    Some(Solution::from(res))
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
