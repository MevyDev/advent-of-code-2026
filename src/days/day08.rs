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

    let mut n = 0;
    while (spec.s.len() as u64) < spec.i + spec.len {
        let sl = &spec.s[n..n + n + 1].to_string();
        spec.s.extend(sl.chars().rev());
        n += 1;
    }

    let res = &spec.s[spec.i as usize..(spec.i + spec.len) as usize];
    Some(Solution::from(res.to_string()))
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

fn part2(_input: String) -> Option<Solution> {
    None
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
