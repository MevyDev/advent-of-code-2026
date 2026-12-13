mod days;

use std::fmt::{Display, Formatter, Result};

use std::path::Path;

use std::time::Duration;

use clap::Parser;
use std::collections::BTreeMap;
use std::{fs::read_to_string, time::Instant};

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
macro_rules! impl_from_for_solution {
    ( $( $ty:ty => $variant:ident ),* $(,)? ) => {
        $(
            impl From<$ty> for Solution {
                fn from(sol: $ty) -> Self {
                    Self::$variant(sol)
                }
            }
        )*
    };
}

impl_from_for_solution! {
    i8    => I8,
    i16   => I16,
    i32   => I32,
    i64   => I64,
    i128  => I128,
    isize => Isize,
    u8    => U8,
    u16   => U16,
    u32   => U32,
    u64   => U64,
    u128  => U128,
    usize => Usize,
    String => Str,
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

fn report(part: u8, res: Option<Solution>, elapsed: Duration, quiet: bool) {
    if quiet {
        if let Some(res) = &res {
            println!("{res}");
        } else {
            println!("none");
        }
        return;
    }
    if let Some(res) = &res {
        println!("Part {part}:");
        println!("    Answer: {res}");
        println!("    Elapsed: {:?}", elapsed);
    } else {
        println!("Part {part}: Not Implemented!")
    }
    println!();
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

    let mut elapsed_map: BTreeMap<i32, Duration> = BTreeMap::new();

    for day in &days_to_run {
        let day = day_get(*day);
        let d = day.d;
        if d == 0 {
            continue;
        }
        let name = day.name;
        let input_file = Path::new(env!("CARGO_MANIFEST_DIR")).join(day.input);
        let input = match read_to_string(&input_file) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: opening the input file: {}", input_file.display());
                eprintln!("error: {e}");
                continue;
            }
        };

        if !cli.quiet {
            println!("*****");
            println!("Day {d}: {name}");
            println!("*****");
            println!();
        }

        let p1_f = day.p1;
        let p2_f = day.p2;

        let mut day_elapsed = Duration::default();

        let time = Instant::now();
        let r = p1_f(input.clone());
        let elapsed = time.elapsed();
        day_elapsed += elapsed;
        report(1, r, elapsed, cli.quiet);

        let time = Instant::now();
        let r = p2_f(input.clone());
        let elapsed = time.elapsed();
        day_elapsed += elapsed;
        report(2, r, elapsed, cli.quiet);

        elapsed_map.insert(d, day_elapsed);
    }

    let total_elapsed: Duration = elapsed_map.iter().map(|(_, v)| v).sum();

    if !cli.quiet && days_to_run.len() >= 2 {
        for p in elapsed_map {
            println!(
                "Day {} took of total time: {:.2}%",
                p.0,
                p.1.as_secs_f64() * 100.0 / total_elapsed.as_secs_f64()
            );
        }

        println!("All days took: {:#?}", total_elapsed);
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
