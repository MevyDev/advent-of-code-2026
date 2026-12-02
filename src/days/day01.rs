use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 1,
    input: "input/day01.txt",
    name: "Dusty Shed",
    p1: part1,
    p2: part2,
};

fn part1(input: String) -> Option<Solution> {
    let mut a: Vec<i64> = input.lines().map(|x| x.parse().unwrap()).collect();
    a.sort_unstable();
    let mut freq: Vec<(i64, i64)> = Vec::new();
    let mut last = a[0];
    let mut cnt = 1;
    for x in &a[1..] {
        let x = *x;
        if x != last {
            freq.push((cnt, last));
            last = x;
            cnt = 0;
        }
        cnt += 1;
    }
    freq.push((cnt, a[a.len() - 1]));
    freq.sort();
    freq.reverse();
    Some(Solution::I64(freq[0..3].iter().map(|x| x.1).product()))
}

fn part2(input: String) -> Option<Solution> {
    let mut a: Vec<i64> = input.lines().map(|x| x.parse().unwrap()).collect();
    a.sort_unstable();
    let mut freq: Vec<(i64, i64)> = Vec::new();
    let mut last = a[0];
    let mut cnt = 1;
    for x in &a[1..] {
        let x = *x;
        if x != last {
            freq.push((cnt, last));
            last = x;
            cnt = 0;
        }
        cnt += 1;
    }
    freq.push((cnt, a[a.len() - 1]));
    freq.sort();
    Some(Solution::I64(freq[0..3].iter().map(|x| x.1).product()))
}
