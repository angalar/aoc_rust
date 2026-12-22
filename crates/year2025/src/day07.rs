use common::{Solution, SolutionPair};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> (usize, usize) {
    let input = read_to_string(path).expect("Failed to read input file");
    let width = input.lines().next().unwrap().len();
    let height = input.lines().count() - 1;
    let mut split_count = 0;
    let mut dp: Vec<usize> = vec![0; width];

    for row in input.lines().map(|line| line.as_bytes()).take(height) {
        for x in 0..width {
            let cell = row[x];
            if cell != b'^' {
                continue;
            }
            let val = dp[x];
            if val > 0 {
                split_count += 1;
                dp[x - 1] += val;
                dp[x + 1] += val;
            }
        }
        for x in 0..width {
            let val = match row[x] {
                b'S' => 1,
                b'^' => 0,
                _ => dp[x],
            };
            dp[x] = val;
        }
    }

    (split_count, dp.iter().sum())
}

pub fn solve() -> SolutionPair {
    let (sol1, sol2) = read_and_parse("inputs/year2025/day07.txt");

    (Solution::from(sol1), Solution::from(sol2))
}
