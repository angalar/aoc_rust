use common::{Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> (Vec<u32>, Vec<u32>) {
    let mut first = Vec::new();
    let mut second = Vec::new();

    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .tuples()
        .for_each(|(a, b)| {
            first.push(a as u32);
            second.push(b as u32);
        });

    (first, second)
}

fn part1(first: &mut [u32], second: &mut [u32]) -> u32 {
    first.sort_unstable();
    second.sort_unstable();

    first
        .iter()
        .zip(second.iter())
        .map(|(a, b)| a.abs_diff(*b))
        .sum()
}

fn part2(first: &[u32], second: &[u32]) -> u32 {
    let mut score = 0;
    let mut left_idx = 0;
    let mut right_idx = 0;

    while left_idx < first.len() && right_idx < second.len() {
        let left = first[left_idx];
        let right = second[right_idx];

        if left == right {
            let mut left_count = 0;
            while left_idx < first.len() && first[left_idx] == left {
                left_count += 1;
                left_idx += 1;
            }

            let mut right_count = 0;
            while right_idx < second.len() && second[right_idx] == right {
                right_count += 1;
                right_idx += 1;
            }

            score += left * left_count * right_count;
        } else if left < right {
            left_idx += 1;
        } else {
            right_idx += 1;
        }
    }

    score
}

pub fn solve() -> SolutionPair {
    let (mut first, mut second) = read_and_parse("inputs/year2024/day01.txt");
    let sol1 = part1(&mut first, &mut second);
    let sol2 = part2(&first, &second);

    (Solution::from(sol1), Solution::from(sol2))
}
