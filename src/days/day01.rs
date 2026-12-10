use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 1,
    input: "src/input/day01.txt",
    name: "Dusty Shed",
    p1: part1,
    p2: part2,
};

#[allow(dead_code)]
fn part1_sort(input: String) -> Option<Solution> {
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

fn part1_ftable(input: String) -> Option<Solution> {
    let a: Vec<i64> = input.lines().map(|x| x.parse().unwrap()).collect();
    let mut freq = [0u8; 1000];
    for x in a {
        freq[x as usize] += 1;
    }

    let mut res: i64 = 1;
    for _ in 0..=2 {
        let mut max = 0;
        for i in 0..=freq.len() - 1 {
            if freq[i] > freq[max] {
                max = i
            }
        }
        res *= max as i64;
        freq[max] = 0;
    }

    Some(Solution::I64(res))
}

fn part1(input: String) -> Option<Solution> {
    part1_ftable(input)
}

#[test]
fn part1_ex() {
    let s = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    assert_eq!(part1(s.to_string()).unwrap(), 186276);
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

#[test]
fn part2_ex() {
    let s = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    assert_eq!(part2(s.to_string()).unwrap(), 193050);
}
