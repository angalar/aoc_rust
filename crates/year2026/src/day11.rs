use common::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::ops::{Sub, SubAssign};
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
    fn apply_inverted(&self, intervals: &mut Vec<Interval>) {
        match self {
            Add(x) => {
                for interval in intervals.iter_mut() {
                    *interval -= *x;
                }
            }
            Sub(x) => {
                for interval in intervals.iter_mut() {
                    *interval = *x - *interval;
                }
            }
            Addb(x, y) => {
                let mut new_intervals = Vec::new();
                for &interval in intervals.iter() {
                    let base_inv = interval - *x;
                    if let Some(intersection) = base_inv.intersect(&Interval::right(*y + 1)) {
                        new_intervals.push(intersection);
                    }
                    if let Some(intersection) = interval.intersect(&Interval::left(*y)) {
                        new_intervals.push(intersection);
                    }
                }
                Interval::simplify(&mut new_intervals);
                *intervals = new_intervals;
            }
            Subb(x, y) => {
                let mut new_intervals = Vec::new();
                for &interval in intervals.iter() {
                    let base_inv = *x - interval;
                    if let Some(intersection) = base_inv.intersect(&Interval::right(*y + 1)) {
                        new_intervals.push(intersection);
                    }
                    if let Some(intersection) = interval.intersect(&Interval::left(*y)) {
                        new_intervals.push(intersection);
                    }
                }
                Interval::simplify(&mut new_intervals);
                *intervals = new_intervals;
            }
            Addl(x, y) => {
                let mut new_intervals = Vec::new();
                for &interval in intervals.iter() {
                    let base_inv = interval - *x;
                    if let Some(intersection) = base_inv.intersect(&Interval::left(*y - 1)) {
                        new_intervals.push(intersection);
                    }
                    if let Some(intersection) = interval.intersect(&Interval::right(*y)) {
                        new_intervals.push(intersection);
                    }
                }
                Interval::simplify(&mut new_intervals);
                *intervals = new_intervals;
            }
            Subl(x, y) => {
                let mut new_intervals = Vec::new();
                for &interval in intervals.iter() {
                    let base_inv = *x - interval;
                    if let Some(intersection) = base_inv.intersect(&Interval::left(*y - 1)) {
                        new_intervals.push(intersection);
                    }
                    if let Some(intersection) = interval.intersect(&Interval::right(*y)) {
                        new_intervals.push(intersection);
                    }
                }
                Interval::simplify(&mut new_intervals);
                *intervals = new_intervals;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    start: i64,
    end: i64,
}

impl Sub<i64> for Interval {
    type Output = Interval;

    fn sub(self, rhs: i64) -> Self::Output {
        Interval::new(self.start - rhs, self.end - rhs)
    }
}

impl SubAssign<i64> for Interval {
    fn sub_assign(&mut self, rhs: i64) {
        self.start -= rhs;
        self.end -= rhs;
    }
}

impl Sub<Interval> for i64 {
    type Output = Interval;

    fn sub(self, rhs: Interval) -> Self::Output {
        Interval::new(self - rhs.end, self - rhs.start)
    }
}

impl Interval {
    fn new(start: i64, end: i64) -> Self {
        Interval { start, end }
    }
    fn left(end: i64) -> Self {
        Interval {
            start: i64::MIN,
            end,
        }
    }
    fn right(start: i64) -> Self {
        Interval {
            start,
            end: i64::MAX,
        }
    }
    fn len(&self) -> usize {
        (self.end - self.start + 1) as usize
    }
    fn is_mergeable(&self, other: &Interval) -> bool {
        self.end >= other.start - 1 && self.start <= other.end + 1
    }
    fn merge(&self, other: &Interval) -> Interval {
        Interval::new(self.start.min(other.start), self.end.max(other.end))
    }
    fn intersect(&self, other: &Interval) -> Option<Interval> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        if start <= end {
            Some(Interval::new(start, end))
        } else {
            None
        }
    }
    fn simplify(intervals: &mut Vec<Interval>) {
        if intervals.len() <= 1 {
            return;
        }
        intervals.sort_unstable();
        let mut write_idx = 0;

        for read_idx in 1..intervals.len() {
            let current = intervals[read_idx];

            if current.is_mergeable(&intervals[write_idx]) {
                intervals[write_idx] = intervals[write_idx].merge(&current);
            } else {
                write_idx += 1;
                intervals[write_idx] = current;
            }
        }

        intervals.truncate(write_idx + 1);
    }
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
fn part2(instructions: &[Instruction]) -> usize {
    let mut intervals = vec![Interval::new(2026, 2026)];
    for instr in instructions.iter().rev() {
        instr.apply_inverted(&mut intervals);
    }

    intervals.iter().map(|interval| interval.len()).sum()
}

pub fn solve() -> SolutionPair {
    let instructions = read_and_parse("inputs/year2026/day11.txt");
    let sol1 = part1(&instructions);
    let sol2 = part2(&instructions);

    (Solution::from(sol1), Solution::from(sol2))
}
