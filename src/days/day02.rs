use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 2,
    input: "input/day02.txt",
    name: "Fulminating Farmland",
    p1: part1,
    p2: part2,
};

fn part1(input: String) -> Option<Solution> {
    let mut pos: i64 = 0;
    for c in input.chars() {
        pos = match c {
            'r' => (pos + 6) / 6 * 6,
            'o' => (pos + 5) / 6 * 6 + 1,
            'y' => (pos + 4) / 6 * 6 + 2,
            'g' => (pos + 3) / 6 * 6 + 3,
            'b' => (pos + 2) / 6 * 6 + 4,
            'v' => (pos + 1) / 6 * 6 + 5,
            _ => pos,
        };
    }

    Some(Solution::I64(pos))
}

#[test]
fn test_part1_example() {
    // let s1 = String::from("vbgyor");
    // let r1 = part1(s1).unwrap();
    // panic!("{r1}");
    // let s1 = String::from("roygbv");
    // let r1 = part1(s1).unwrap();
    // panic!("{r1}");
    // let s1 = String::from("vvvvvv");
    // let r1 = part1(s1).unwrap();
    // panic!("{r1}");
}

fn part2(_input: String) -> Option<Solution> {
    return None;
}
