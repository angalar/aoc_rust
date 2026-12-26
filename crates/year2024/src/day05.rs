use common::{Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> ([u128; 100], Vec<Vec<u8>>) {
    let input = read_to_string(path).expect("Failed to read input file");
    let (rules, updates) = input.split_once("\n\n").unwrap();
    let rules =
        rules
            .iter_unsigned()
            .map(|n| n as usize)
            .tuples()
            .fold([0u128; 100], |mut acc, (a, b)| {
                acc[b] |= 1 << a;
                acc
            });
    let updates = updates
        .lines()
        .map(|line| line.iter_unsigned().map(|n| n as u8).collect())
        .collect();

    (rules, updates)
}

fn topological_order(rules: &[u128; 100], update: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let mut remaining: u128 = update.iter().fold(0, |acc, &n| acc | (1 << n));

    while remaining != 0 {
        let mut iter = remaining;
        while iter != 0 {
            let node = iter.trailing_zeros() as usize;
            iter &= iter - 1;

            if (rules[node] & remaining) == 0 {
                out.push(node as u8);
                remaining &= !(1 << node);
                break;
            }
        }
    }
}

fn solve_both(rules: &[u128; 100], updates: &[Vec<u8>]) -> (u64, u64) {
    let mut out = Vec::new();

    updates
        .iter()
        .map(|u| {
            topological_order(rules, u, &mut out);
            if out == *u {
                (u[u.len() / 2] as u64, 0)
            } else {
                (0, out[out.len() / 2] as u64)
            }
        })
        .fold((0, 0), |(acc1, acc2), (v1, v2)| (acc1 + v1, acc2 + v2))
}

pub fn solve() -> SolutionPair {
    let (rules, updates) = read_and_parse("inputs/year2024/day05.txt");
    let (sol1, sol2) = solve_both(&rules, &updates);

    (Solution::from(sol1), Solution::from(sol2))
}
