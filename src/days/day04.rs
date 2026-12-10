use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 4,
    input: "src/input/day04.txt",
    name: "Perilous Pier",
    p1: part1,
    p2: part2,
};

fn min_period(s: &str) -> i32 {
    let byte_to_mask = |b: u8| match b {
        b'r' => 0b100000u8,
        b'o' => 0b010000u8,
        b'y' => 0b001000u8,
        b'g' => 0b000100u8,
        b'b' => 0b000010u8,
        b'v' => 0b000001u8,
        _ => 0b111111u8,
    };
    let m: Vec<u8> = s.bytes().map(byte_to_mask).collect();
    let mut a: Vec<u8> = vec![0; s.len()];
    'outer: for ln in 1..=s.len() {
        let a = &mut a[..ln];
        a.fill(0b111111u8);
        let mut j = 0;
        for b in &m {
            a[j] &= b;
            if a[j] == 0 {
                continue 'outer;
            }
            j += 1;
            if j == ln {
                j = 0;
            }
        }
        return ln as i32;
    }
    0
}

fn part1(input: String) -> Option<Solution> {
    let mut res = 0;
    for s in input.lines() {
        res += min_period(s);
    }

    Some(Solution::from(res))
}

#[test]
fn part1_ex() {
    let s = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    assert_eq!(part1(s.to_string()).unwrap(), 16);
}

fn part2(input: String) -> Option<Solution> {
    let s = input.replace('\n', "");
    Some(Solution::from(min_period(&s)))
}

#[test]
fn part2_ex() {
    let s = "\nrro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
    assert_eq!(part2(s.to_string()).unwrap(), 16);
}
