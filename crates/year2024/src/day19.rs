use common::{Solution, SolutionPair};
use std::fs::read_to_string;

fn get_idx(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'g' => 1,
        b'b' => 2,
        b'w' => 3,
        b'u' => 4,
        _ => panic!("Invalid character: {}", b as char),
    }
}

fn get_bucket(towel: &[u8]) -> usize {
    let first = get_idx(towel[0]);
    let second = towel.get(1).map_or(0, |&b| get_idx(b) + 1);
    (second << 3) | first
}

fn read_and_parse(path: &str) -> ([Vec<&[u8]>; 45], Vec<&[u8]>) {
    let input = Box::leak(Box::new(
        read_to_string(path).expect("Failed to read input file"),
    ));
    let mut towels = [const { Vec::new() }; 45];
    let (towels_str, designs) = input.split_once("\n\n").unwrap();
    for towel in towels_str.split(", ") {
        let towel = towel.as_bytes();
        let idx = get_bucket(towel);
        towels[idx].push(towel);
    }
    let designs = designs.lines().map(|s| s.as_bytes()).collect();

    (towels, designs)
}

fn combinations(towels: &[Vec<&[u8]>; 45], design: &[u8], dp: &mut [usize; 100]) -> usize {
    dp[design.len()] = 1;

    for i in (0..design.len()).rev() {
        for towel in &towels[get_bucket(&design[i..i + 1])] {
            dp[i] += dp[i + towel.len()];
        }
        if i + 1 < design.len() {
            for towel in towels[get_bucket(&design[i..])]
                .iter()
                .filter(|&&towel| design[i..].starts_with(towel))
            {
                dp[i] += dp[i + towel.len()];
            }
        }
    }

    dp[0]
}

fn solve_both(towels: &[Vec<&[u8]>; 45], designs: &[&[u8]]) -> (usize, usize) {
    let mut sol1 = 0;
    let mut sol2 = 0;
    let mut dp = [0; 100];

    for design in designs {
        let count = combinations(towels, design, &mut dp);
        if count > 0 {
            sol1 += 1;
            sol2 += count;
        }
        dp[..=design.len()].fill(0);
    }

    (sol1, sol2)
}

pub fn solve() -> SolutionPair {
    let (towels, designs) = read_and_parse("inputs/year2024/day19.txt");
    let (sol1, sol2) = solve_both(&towels, &designs);

    (Solution::from(sol1), Solution::from(sol2))
}
