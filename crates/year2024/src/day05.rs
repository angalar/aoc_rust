use common::{Solution, SolutionPair, StrExt};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> (FxHashMap<u8, Vec<u8>>, Vec<Vec<u8>>) {
    let input = read_to_string(path).expect("Failed to read input file");
    let (first, second) = input.split_once("\n\n").unwrap();
    let mut rules: FxHashMap<u8, Vec<u8>> = FxHashMap::default();

    first
        .iter_unsigned()
        .map(|n| n as u8)
        .tuples()
        .for_each(|(a, b)| {
            rules.entry(b).or_default().push(a);
        });

    let updates = second
        .lines()
        .map(|line| line.iter_unsigned().map(|n| n as u8).collect())
        .collect();

    (rules, updates)
}

fn get_subrules(rules: &FxHashMap<u8, Vec<u8>>, update: &[u8]) -> FxHashMap<u8, Vec<u8>> {
    update
        .iter()
        .map(|&u| {
            let Some(r) = rules.get(&u) else {
                return (u, vec![]);
            };
            let subrules = r
                .iter()
                .filter(|&&sub| update.contains(&sub))
                .copied()
                .collect();
            (u, subrules)
        })
        .collect()
}

fn topological_order(mut rules: FxHashMap<u8, Vec<u8>>) -> Vec<u8> {
    let mut order = Vec::new();
    let mut queue: VecDeque<u8> = rules
        .iter()
        .filter(|(_, v)| v.is_empty())
        .map(|(&k, _)| k)
        .collect();

    while let Some(node) = queue.pop_front() {
        order.push(node);
        rules.remove(&node);

        for (key, value) in rules.iter_mut() {
            value.retain(|&x| x != node);
            if value.is_empty() {
                queue.push_back(*key);
            }
        }
    }

    order
}

fn solve_both(rules: &FxHashMap<u8, Vec<u8>>, updates: &[Vec<u8>]) -> (u64, u64) {
    updates
        .iter()
        .map(|u| {
            let subrules = get_subrules(rules, u);
            let order = topological_order(subrules);
            (u, order)
        })
        .fold((0u64, 0u64), |(p1, p2), (u, order)| {
            if order == *u {
                (p1 + u[u.len() / 2] as u64, p2)
            } else {
                (p1, p2 + order[order.len() / 2] as u64)
            }
        })
}

pub fn solve() -> SolutionPair {
    let (rules, updates) = read_and_parse("inputs/year2024/day05.txt");
    let (sol1, sol2) = solve_both(&rules, &updates);

    (Solution::from(sol1), Solution::from(sol2))
}
