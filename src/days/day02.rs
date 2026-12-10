use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 2,
    input: "src/input/day02.txt",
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
fn part1_ex() {
    let s = String::from("roygbv");
    let r = part1(s).unwrap();
    assert_eq!(r, 11);
    let s = String::from("vbgyor");
    let r = part1(s).unwrap();
    assert_eq!(r, 30);
    let s = String::from("vvvvvv");
    let r = part1(s).unwrap();
    assert_eq!(r, 35);
}

fn part2(input: String) -> Option<Solution> {
    let mut pos: i32 = 0;
    let mut cnts: [i32; 128] = [0; 128];
    for c in input.chars() {
        cnts[c as usize] += 1;
    }
    for _ in 0..input.len() {
        let ar: [(i32, char); 6] = [
            (((pos + 6) / 6 * 6) * ((cnts['r' as usize] > 0) as i32), 'r'),
            (
                ((pos + 5) / 6 * 6 + 1) * ((cnts['o' as usize] > 0) as i32),
                'o',
            ),
            (
                ((pos + 4) / 6 * 6 + 2) * ((cnts['y' as usize] > 0) as i32),
                'y',
            ),
            (
                ((pos + 3) / 6 * 6 + 3) * ((cnts['g' as usize] > 0) as i32),
                'g',
            ),
            (
                ((pos + 2) / 6 * 6 + 4) * ((cnts['b' as usize] > 0) as i32),
                'b',
            ),
            (
                ((pos + 1) / 6 * 6 + 5) * ((cnts['v' as usize] > 0) as i32),
                'v',
            ),
        ];
        let mx = ar.iter().max().unwrap();
        if cnts[mx.1 as usize] > 0 {
            cnts[mx.1 as usize] -= 1;
            pos = mx.0;
        }
    }

    Some(Solution::I32(pos))
}

#[test]
fn part2_ex() {
    let s = String::from("vrvbvg");
    let r = part2(s).unwrap();
    assert_eq!(r, 33);
    let s = String::from("groovyyoyo");
    let r = part2(s).unwrap();
    assert_eq!(r, 55);
    let s = String::from("roygbvroygbvroygbv");
    let r = part2(s).unwrap();
    assert_eq!(r, 103);
}
