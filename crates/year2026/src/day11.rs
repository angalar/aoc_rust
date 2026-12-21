use common::{Interval, Solution, SolutionPair};
use std::fs::read_to_string;
use std::mem::swap;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Add(i64),
    Sub(i64),
    Addb(i64, i64),
    Subb(i64, i64),
    Addl(i64, i64),
    Subl(i64, i64),
}
use Instruction::*;

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.len() == 5 {
            if tokens[3] == "+" {
                Ok(Add(tokens[4].parse().map_err(|_| ())?))
            } else {
                Ok(Sub(tokens[2].parse().map_err(|_| ())?))
            }
        } else {
            match (tokens[3], tokens[7]) {
                ("+", "<") => Ok(Addl(
                    tokens[4].parse().map_err(|_| ())?,
                    tokens[8].parse().map_err(|_| ())?,
                )),
                ("-", "<") => Ok(Subl(
                    tokens[2].parse().map_err(|_| ())?,
                    tokens[8].parse().map_err(|_| ())?,
                )),
                ("+", ">") => Ok(Addb(
                    tokens[4].parse().map_err(|_| ())?,
                    tokens[8].parse().map_err(|_| ())?,
                )),
                ("-", ">") => Ok(Subb(
                    tokens[2].parse().map_err(|_| ())?,
                    tokens[8].parse().map_err(|_| ())?,
                )),
                _ => Err(()),
            }
        }
    }
}

impl Instruction {
    fn apply(&self, acc: &mut i64) {
        match self {
            Add(x) => *acc += x,
            Sub(x) => *acc = x - *acc,
            Addb(x, y) => {
                if *acc > *y {
                    *acc += x
                }
            }
            Subb(x, y) => {
                if *acc > *y {
                    *acc = x - *acc
                }
            }
            Addl(x, y) => {
                if *acc < *y {
                    *acc += x
                }
            }
            Subl(x, y) => {
                if *acc < *y {
                    *acc = x - *acc
                }
            }
        }
    }
    fn apply_inverted(
        &self,
        intervals: &mut Vec<Interval<i64>>,
        new_intervals: &mut Vec<Interval<i64>>,
    ) {
        match self {
            Add(x) => {
                for interval in intervals.iter_mut() {
                    *interval -= *x;
                }
            }
            Sub(x) => {
                for interval in intervals.iter_mut() {
                    *interval = -(*interval - *x);
                }
            }
            Addb(x, y) => {
                invert_helper(intervals, new_intervals, *x, *y, true, false);
            }
            Subb(x, y) => {
                invert_helper(intervals, new_intervals, *x, *y, false, false);
            }
            Addl(x, y) => {
                invert_helper(intervals, new_intervals, *x, *y, true, true);
            }
            Subl(x, y) => {
                invert_helper(intervals, new_intervals, *x, *y, false, true);
            }
        }
    }
}

fn invert_helper(
    intervals: &mut Vec<Interval<i64>>,
    new_intervals: &mut Vec<Interval<i64>>,
    x: i64,
    y: i64,
    is_add: bool,
    is_less: bool,
) {
    new_intervals.clear();
    for &interval in intervals.iter() {
        let mut base_inv = interval - x;
        if !is_add {
            base_inv = -base_inv;
        }
        let (active, inactive) = if is_less {
            (Interval::at_most(y - 1), Interval::at_least(y))
        } else {
            (Interval::at_least(y + 1), Interval::at_most(y))
        };

        if let Some(intersection) = base_inv.intersect(&active) {
            new_intervals.push(intersection);
        }
        if let Some(intersection) = interval.intersect(&inactive) {
            new_intervals.push(intersection);
        }
    }
    Interval::simplify(new_intervals);
    swap(intervals, new_intervals);
}

fn read_and_parse(path: &str) -> Vec<Instruction> {
    read_to_string(path)
        .expect("Failed to read file")
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn part1(instructions: &[Instruction]) -> i64 {
    let mut acc = 2026;
    for instr in instructions {
        instr.apply(&mut acc);
    }

    acc
}
fn part2(instructions: &[Instruction]) -> i64 {
    let mut intervals = vec![Interval::singleton(2026)];
    let mut new_intervals = Vec::new();
    for instr in instructions.iter().rev() {
        instr.apply_inverted(&mut intervals, &mut new_intervals);
    }

    intervals.iter().map(|interval| interval.length()).sum()
}

pub fn solve() -> SolutionPair {
    let instructions = read_and_parse("inputs/year2026/day11.txt");
    let sol1 = part1(&instructions);
    let sol2 = part2(&instructions);

    (Solution::from(sol1), Solution::from(sol2))
}
