use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 8,
    input: "input/day08.txt",
    name: "Word Pass",
    p1: part1,
    p2: part2,
};

fn parse_input(s: String) -> (String, usize, usize) {
    let mut lines = s.lines().filter(|x| !x.is_empty());
    let s = lines
        .next()
        .unwrap()
        .replace("Seed:", "")
        .trim()
        .to_string();
    let start: usize = lines
        .next()
        .unwrap()
        .replace("Password start:", "")
        .trim()
        .parse()
        .unwrap();
    let len: usize = lines
        .next()
        .unwrap()
        .replace("Password length:", "")
        .trim()
        .parse()
        .unwrap();
    assert!(lines.next().is_none());
    (s, start, len)
}

fn part1(input: String) -> Option<Solution> {
    let (mut s, start, len) = parse_input(input);

    let end = start + len - 1;

    let mut n = 0;
    while s.len() <= end {
        let sl = &s[n..n + n + 1].to_string();
        s.extend(sl.chars().rev());
        n += 1;
    }

    let res = &s[start - 1..end];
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

fn part2(input: String) -> Option<Solution> {
    return None;
    let (mut s, start, len) = parse_input(input);
    let start = start + 100000000000000 - 1;

    let end = start + len;

    let mut n = 0;
    while s.len() < end {
        let sl = &s[n..n + n + 1].to_string();
        s.extend(sl.chars().rev());
        n += 1;
    }

    let res = &s[start - 1..end];
    Some(Solution::from(res.to_string()))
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
