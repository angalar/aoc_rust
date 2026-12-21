use common::{Interval, Solution, SolutionPair};
use std::fs::read_to_string;

fn part1(intervals: &[Interval<u64>], values: &[u64]) -> usize {
    values
        .iter()
        .filter(|&&value| {
            intervals
                .binary_search_by(|interval| {
                    if interval.end() < value {
                        std::cmp::Ordering::Less
                    } else if interval.start() > value {
                        std::cmp::Ordering::Greater
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .is_ok()
        })
        .count()
}

fn part2(intervals: &[Interval<u64>]) -> u64 {
    intervals.iter().map(|interval| interval.length()).sum()
}

fn read_and_parse(path: &str) -> (Vec<Interval<u64>>, Vec<u64>) {
    let input = read_to_string(path).expect("Failed to read input file");
    let (first, second) = input.split_once("\n\n").unwrap();
    let mut intervals = first
        .lines()
        .map(|line| {
            let (start, end) = line.split_once('-').unwrap();
            Interval::new(start.parse().unwrap(), end.parse().unwrap())
        })
        .collect();
    Interval::simplify(&mut intervals);
    let values = second.lines().map(|line| line.parse().unwrap()).collect();

    (intervals, values)
}

pub fn solve() -> SolutionPair {
    let (intervals, values) = read_and_parse("inputs/year2025/day05.txt");
    let sol1 = part1(&intervals, &values);
    let sol2 = part2(&intervals);

    (Solution::from(sol1), Solution::from(sol2))
}
