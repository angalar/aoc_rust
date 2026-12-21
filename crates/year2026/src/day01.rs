use common::{Solution, SolutionPair, StrExt};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> [(u32, u32); 1000] {
    let ids: Vec<u32> = read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .map(|id| id as u32)
        .collect();
    let mut counts: [(u32, u32); 1000] = std::array::from_fn(|id| (id as u32, 0));
    for id in ids {
        counts[id as usize].1 += 1;
    }
    counts.sort_by_key(|&(_, count)| count);

    counts
}

fn part1(counts: &[(u32, u32)]) -> u32 {
    counts.iter().rev().take(3).map(|&(id, _)| id).product()
}

fn part2(counts: &[(u32, u32)]) -> u32 {
    counts
        .iter()
        .filter(|&&(_, count)| count > 0)
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

pub fn solve() -> SolutionPair {
    let counts = read_and_parse("inputs/year2026/day01.txt");
    let sol1 = part1(&counts);
    let sol2 = part2(&counts);

    (Solution::from(sol1), Solution::from(sol2))
}
