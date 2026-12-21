use common::{Interval, Solution, SolutionPair, StrExt};
use itertools::Itertools;
use rustc_hash::FxHashSet;
use std::fs::read_to_string;

fn num_digits(n: u64) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}

fn get_divisors(n: u8, max: u8) -> impl Iterator<Item = u8> {
    (2..=n.min(max)).filter(move |&d| n.is_multiple_of(d))
}

fn spread(interval: Interval<u64>) -> impl Iterator<Item = Interval<u64>> {
    let start_digits = num_digits(interval.start());
    let end_digits = num_digits(interval.end());
    (start_digits..=end_digits).map(move |digits| {
        let lower_bound = if digits == start_digits {
            interval.start()
        } else {
            10u64.pow(digits - 1)
        };
        let upper_bound = if digits == end_digits {
            interval.end()
        } else {
            10u64.pow(digits) - 1
        };
        Interval::new(lower_bound, upper_bound)
    })
}

fn get_incorrect_numbers(interval: Interval<u64>, max_divisor: u8, results: &mut FxHashSet<u64>) {
    let start_len = num_digits(interval.start());
    if start_len != num_digits(interval.end()) {
        for sub_interval in spread(interval) {
            get_incorrect_numbers(sub_interval, max_divisor, results);
        }
    } else {
        for div in get_divisors(start_len as u8, max_divisor) {
            let part_len = start_len / div as u32;
            let factor = (10u64.pow(start_len) - 1) / (10u64.pow(part_len) - 1);
            let mut min_x = interval.start() / factor;
            if !interval.start().is_multiple_of(factor) {
                min_x += 1;
            }
            let max_x = interval.end() / factor;
            for x in min_x..=max_x {
                results.insert(x * factor);
            }
        }
    }
}

fn read_and_parse(path: &str) -> Vec<Interval<u64>> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .tuples()
        .map(|(start, end)| Interval::new(start, end))
        .collect()
}

fn part1(intervals: &[Interval<u64>]) -> u64 {
    let mut incorrect_id = FxHashSet::default();
    for &interval in intervals {
        get_incorrect_numbers(interval, 2, &mut incorrect_id);
    }
    incorrect_id.iter().sum()
}

fn part2(intervals: &[Interval<u64>]) -> u64 {
    let mut incorrect_id = FxHashSet::default();
    for &interval in intervals {
        get_incorrect_numbers(interval, 10, &mut incorrect_id);
    }
    incorrect_id.iter().sum()
}

pub fn solve() -> SolutionPair {
    let intervals = read_and_parse("inputs/year2025/day02.txt");
    let sol1 = part1(&intervals);
    let sol2 = part2(&intervals);

    (Solution::from(sol1), Solution::from(sol2))
}
