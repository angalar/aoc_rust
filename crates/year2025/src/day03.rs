use common::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::str::FromStr;

struct BatteryBank {
    batteries: Vec<u8>,
}

impl FromStr for BatteryBank {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let batteries = s.trim().bytes().map(|b| b - b'0').collect();
        Ok(BatteryBank { batteries })
    }
}

impl BatteryBank {
    fn get_biggest_number(&self, num_len: u8) -> u64 {
        let mut stack = Vec::new();
        let mut remove = self.batteries.len() as u8 - num_len;

        for &b in &self.batteries {
            while let Some(&top) = stack.last() {
                if remove > 0 && b > top {
                    stack.pop();
                    remove -= 1;
                } else {
                    break;
                }
            }
            stack.push(b);
        }

        stack
            .iter()
            .take(num_len as usize)
            .fold(0, |acc, &b| acc * 10 + b as u64)
    }
}

fn read_and_parse(path: &str) -> Vec<BatteryBank> {
    read_to_string(path)
        .expect("Failed to read input file")
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn part1(banks: &[BatteryBank]) -> u64 {
    banks.iter().map(|bank| bank.get_biggest_number(2)).sum()
}

fn part2(banks: &[BatteryBank]) -> u64 {
    banks.iter().map(|bank| bank.get_biggest_number(12)).sum()
}

pub fn solve() -> SolutionPair {
    let banks = read_and_parse("inputs/year2025/day03.txt");
    let sol1 = part1(&banks);
    let sol2 = part2(&banks);

    (Solution::from(sol1), Solution::from(sol2))
}
