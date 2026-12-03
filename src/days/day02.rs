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
