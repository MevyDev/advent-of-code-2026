use crate::{Day, Solution};

pub const DAY: Day = Day {
    d: 11,
    input: "src/input/day11.txt",
    name: "Sprawling Warehouse",
    p1: part1,
    p2: part2,
};

#[derive(Clone, Copy)]
enum Condition {
    None,
    Greater(i64),
    Lesser(i64),
}

impl Condition {
    fn works(self, acc: i64) -> bool {
        match self {
            Condition::None => true,
            Condition::Greater(x) => acc > x,
            Condition::Lesser(x) => acc < x,
        }
    }
}

#[derive(Clone, Copy)]
enum Operation {
    AddDelta(i64),
    SubFrom(i64),
}

impl Operation {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Operation::AddDelta(x) => acc + x,
            Operation::SubFrom(x) => x - acc,
        }
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    c: Condition,
    o: Operation,
}

impl Instruction {
    fn apply(self, acc: i64) -> i64 {
        if self.c.works(acc) {
            self.o.apply(acc)
        } else {
            acc
        }
    }
}

fn parse_instructions(s: String) -> Vec<Instruction> {
    let mut res: Vec<Instruction> = Vec::with_capacity(200);
    for l in s.lines().filter(|l| !l.is_empty()) {
        let l: Vec<&str> = l.split(' ').filter(|p| !p.is_empty()).collect();
        assert!(l.len() >= 5);
        let o = match l[3] {
            "-" => Operation::SubFrom(l[2].parse().unwrap()),
            "+" => Operation::AddDelta(l[4].parse().unwrap()),
            _ => unreachable!(),
        };
        // condition
        let c = if l.len() == 5 {
            Condition::None
        } else {
            match l[7] {
                ">" => Condition::Greater(l[8].parse().unwrap()),
                "<" => Condition::Lesser(l[8].parse().unwrap()),
                _ => unreachable!(),
            }
        };
        res.push(Instruction { c, o });
    }
    res
}

fn part1(input: String) -> Option<Solution> {
    let instructions = parse_instructions(input);
    let mut acc = 2026;
    for instr in instructions.iter() {
        acc = instr.apply(acc);
    }
    Some(Solution::from(acc))
}

#[test]
fn part1_ex() {
    let s = String::from(
        "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
    );
    assert_eq!(part1(s).unwrap(), 3545);
}

fn part2(_input: String) -> Option<Solution> {
    None
}
