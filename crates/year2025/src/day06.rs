use common::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::ops::Range;

fn read_and_parse(path: &str) -> (u64, u64) {
    let input = read_to_string(path).expect("Failed to read input file");
    let table: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let height = table.len();

    let mut part1 = 0;
    let mut part2 = 0;

    let mut right = table[0].len();

    for (left, &op) in table
        .last()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b != b' ')
        .rev()
    {
        let horizontal = accumulate_range(0..height - 1, left..right, &table, true);
        let vertical = accumulate_range(left..right, 0..height - 1, &table, false);

        if op == b'+' {
            part1 += horizontal.sum::<u64>();
            part2 += vertical.sum::<u64>();
        } else {
            part1 += horizontal.product::<u64>();
            part2 += vertical.product::<u64>();
        }

        right = left.saturating_sub(1);
    }

    (part1, part2)
}

fn accumulate_range<'a>(
    outer: Range<usize>,
    inner: Range<usize>,
    table: &'a [&[u8]],
    is_horizontal: bool,
) -> impl Iterator<Item = u64> + 'a {
    outer.map(move |a| {
        inner
            .clone()
            .filter_map(move |b| {
                let b = if is_horizontal {
                    table[a][b]
                } else {
                    table[b][a]
                };
                if b != b' ' {
                    Some((b - b'0') as u64)
                } else {
                    None
                }
            })
            .fold(0, |acc, x| acc * 10 + x)
    })
}

pub fn solve() -> SolutionPair {
    let (sol1, sol2) = read_and_parse("inputs/year2025/day06.txt");

    (Solution::from(sol1), Solution::from(sol2))
}
