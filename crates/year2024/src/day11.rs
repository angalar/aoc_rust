use common::{Solution, SolutionPair, StrExt};
use rustc_hash::FxHashMap;
use std::fs::read_to_string;
use std::mem::swap;

fn read_and_parse(path: &str) -> FxHashMap<u64, usize> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .map(|stone| (stone, 1))
        .collect()
}

fn next_stones(stone: u64) -> impl Iterator<Item = u64> {
    let (first, second) = if stone == 0 {
        (1, None)
    } else {
        let digits = stone.ilog10() + 1;
        if digits & 1 == 0 {
            let divisor = 10u64.pow(digits / 2);
            (stone / divisor, Some(stone % divisor))
        } else {
            (stone * 2024, None)
        }
    };

    std::iter::once(first).chain(second)
}

fn solve_both(mut stones: FxHashMap<u64, usize>) -> (usize, usize) {
    let mut sol1 = 0;
    let mut new_stones = FxHashMap::with_capacity_and_hasher(1 << 12, Default::default());
    stones.reserve(1 << 12);

    for i in 0..75 {
        if i == 25 {
            sol1 = stones.values().sum();
        }
        for (&stone, &count) in stones.iter() {
            for next in next_stones(stone) {
                *new_stones.entry(next).or_insert(0) += count;
            }
        }
        swap(&mut stones, &mut new_stones);
        new_stones.clear();
    }

    (sol1, stones.values().sum())
}

pub fn solve() -> SolutionPair {
    let stones = read_and_parse("inputs/year2024/day11.txt");
    let (sol1, sol2) = solve_both(stones);

    (Solution::from(sol1), Solution::from(sol2))
}
