use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 4,
    input: "input/day04.txt",
    name: "Perilous Pier",
    p1: part1,
    p2: part2,
};

fn part1(input: String) -> Option<Solution> {
    let mut res = 0;
    for s in input.lines() {
        let s: Vec<char> = s.trim().chars().collect();
        let mut a: Vec<u8> = Vec::new();
        a.reserve(s.len());
        for ln in 1..=s.len() {
            a.resize(ln, 0b111111u8);
            a.fill(0b111111u8);
            for i in 0..s.len() {
                let c = s[i];
                a[i % ln] &= match c {
                    'r' => 0b100000u8,
                    'o' => 0b010000u8,
                    'y' => 0b001000u8,
                    'g' => 0b000100u8,
                    'b' => 0b000010u8,
                    'v' => 0b000001u8,
                    _ => 0b111111u8,
                };
            }
            if !a.contains(&0) {
                res += ln;
                break;
            }
        }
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
    part1(s)
}

#[test]
fn part2_ex() {
    let s = "\nrro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
    assert_eq!(part2(s.to_string()).unwrap(), 16);
}
