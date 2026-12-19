use common::{Solution, SolutionPair};
use std::fs::read_to_string;

fn get_price(code: &[u8]) -> usize {
    let length = code.len();

    'outer: for period in 1..length {
        for offset in 0..period {
            let mut expected_color: Option<u8> = None;
            for i in (offset..length).step_by(period) {
                let current_color = code[i];
                if current_color != b'?' {
                    match expected_color {
                        Some(expected) => {
                            if current_color != expected {
                                continue 'outer;
                            }
                        }
                        None => {
                            expected_color = Some(current_color);
                        }
                    }
                }
            }
        }
        return period;
    }

    length
}

fn part1(codes: &str) -> usize {
    codes.lines().map(|line| get_price(line.as_bytes())).sum()
}

fn part2(codes: &str) -> usize {
    get_price(codes.as_bytes())
}

pub fn solve() -> SolutionPair {
    let mut codes = read_to_string("inputs/year2026/day04.txt").expect("Failed to read input file");
    let sol1 = part1(&codes);
    codes.retain(|c| !c.is_whitespace());
    let sol2 = part2(&codes);

    (Solution::from(sol1), Solution::from(sol2))
}
