mod days;

use std::fmt::{Display, Formatter, Result};

use std::{fs::read_to_string, time::Instant};

use clap::Parser;

use days::{day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    days: Vec<i32>,

    #[arg(short, long, default_value_t = false)]
    quiet: bool,

    #[arg(short, long, default_value_t = false)]
    all: bool,
}

#[derive(Debug)]
pub enum Solution {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    Usize(usize),
    Str(String),
}
impl From<i8> for Solution {
    fn from(sol: i8) -> Self {
        Self::I8(sol)
    }
}
impl From<i16> for Solution {
    fn from(sol: i16) -> Self {
        Self::I16(sol)
    }
}
impl From<i32> for Solution {
    fn from(sol: i32) -> Self {
        Self::I32(sol)
    }
}
impl From<i64> for Solution {
    fn from(sol: i64) -> Self {
        Self::I64(sol)
    }
}
impl From<i128> for Solution {
    fn from(sol: i128) -> Self {
        Self::I128(sol)
    }
}
impl From<isize> for Solution {
    fn from(sol: isize) -> Self {
        Self::Isize(sol)
    }
}
impl From<u8> for Solution {
    fn from(sol: u8) -> Self {
        Self::U8(sol)
    }
}
impl From<u16> for Solution {
    fn from(sol: u16) -> Self {
        Self::U16(sol)
    }
}
impl From<u32> for Solution {
    fn from(sol: u32) -> Self {
        Self::U32(sol)
    }
}
impl From<u64> for Solution {
    fn from(sol: u64) -> Self {
        Self::U64(sol)
    }
}
impl From<u128> for Solution {
    fn from(sol: u128) -> Self {
        Self::U128(sol)
    }
}
impl From<usize> for Solution {
    fn from(sol: usize) -> Self {
        Self::Usize(sol)
    }
}
impl From<String> for Solution {
    fn from(sol: String) -> Self {
        Self::Str(sol)
    }
}

impl Display for Solution {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Solution::I8(x) => x.fmt(f),
            Solution::I16(x) => x.fmt(f),
            Solution::I32(x) => x.fmt(f),
            Solution::I64(x) => x.fmt(f),
            Solution::I128(x) => x.fmt(f),
            Solution::Isize(x) => x.fmt(f),
            Solution::U8(x) => x.fmt(f),
            Solution::U16(x) => x.fmt(f),
            Solution::U32(x) => x.fmt(f),
            Solution::U64(x) => x.fmt(f),
            Solution::U128(x) => x.fmt(f),
            Solution::Usize(x) => x.fmt(f),
            Solution::Str(x) => x.fmt(f),
        }
    }
}

impl Solution {
    fn as_i128(&self) -> Option<i128> {
        use Solution::*;
        Some(match *self {
            I8(v) => v as i128,
            I16(v) => v as i128,
            I32(v) => v as i128,
            I64(v) => v as i128,
            I128(v) => v,
            Isize(v) => v as i128,
            U8(v) => v as i128,
            U16(v) => v as i128,
            U32(v) => v as i128,
            U64(v) => v as i128,
            U128(v) => return i128::try_from(v).ok(),
            Usize(v) => v as i128,
            Str(_) => return None,
        })
    }
}

impl PartialEq<i128> for Solution {
    fn eq(&self, other: &i128) -> bool {
        self.as_i128() == Some(*other)
    }
}
impl PartialEq<Solution> for i128 {
    fn eq(&self, other: &Solution) -> bool {
        other == self
    }
}

pub struct Day {
    d: i32,
    input: &'static str,
    name: &'static str,
    p1: fn(String) -> Option<Solution>,
    p2: fn(String) -> Option<Solution>,
}

fn main() {
    let cli = Cli::parse();

    // ensure only valid days
    let res = cli.days.iter().copied().try_for_each(|v: i32| {
        if !(1..=12).contains(&v) {
            Err(v)
        } else {
            Ok(())
        }
    });
    if let Err(bad) = res {
        eprintln!("Day {bad} doesn't exist!");
    }

    let days_to_run: Vec<i32> = if cli.all || cli.days.is_empty() {
        (1..=12).collect()
    } else {
        cli.days
    };

    for day in days_to_run {
        let day = day_get(day);
        let d = day.d;
        if d == 0 {
            continue;
        }
        let name = day.name;
        let input_file = day.input;
        let input = match read_to_string(input_file) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: opening the input file: {input_file}");
                eprintln!("error: {e}");
                continue;
            }
        };
        let p1_f = day.p1;
        let p2_f = day.p2;

        let time = Instant::now();
        let p1_res = p1_f(input.clone());
        let p1_elapsed = time.elapsed().as_micros();

        let time = Instant::now();
        let p2_res = p2_f(input);
        let p2_elapsed = time.elapsed().as_micros();

        println!("*****");
        println!("Day {d}: {name}");
        println!("*****");
        println!();
        if let Some(res) = &p1_res {
            println!("Part 1:");
            println!("    Answer: {res}");
            println!("    Elapsed: {p1_elapsed} us");
        } else {
            println!("Part 1: Not Implemented!")
        }
        println!();
        if let Some(res) = &p2_res {
            println!("Part 2:");
            println!("    Answer: {res}");
            println!("    Elapsed: {p2_elapsed} us");
        } else {
            println!("Part 2: Not Implemented!")
        }
        println!();
    }
}

fn day_get(d: i32) -> Day {
    match d {
        1 => day01::DAY,
        2 => day02::DAY,
        3 => day03::DAY,
        4 => day04::DAY,
        5 => day05::DAY,
        6 => day06::DAY,
        7 => day07::DAY,
        8 => day08::DAY,
        9 => day09::DAY,
        10 => day10::DAY,
        11 => day11::DAY,
        12 => day12::DAY,
        _ => unimplemented!(),
    }
}
