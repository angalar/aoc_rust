use common::{Solution, SolutionPair};
use std::collections::VecDeque;
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
enum Button {
    Bksp,
    Oct,
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace { from: u64, to: u64 },
}
use Button::*;

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bksp" => Ok(Bksp),
            "oct" => Ok(Oct),
            _ if s.starts_with("*") => {
                let num = s[1..].parse().map_err(|_| ())?;

                Ok(Mul(num))
            }
            _ if s.starts_with("/") => {
                let num = s[1..].parse().map_err(|_| ())?;

                Ok(Div(num))
            }
            _ if s.contains("->") => {
                let (from, to) = s.split_once("->").ok_or(())?;
                let from = from.parse().map_err(|_| ())?;
                let to = to.parse().map_err(|_| ())?;

                Ok(Replace { from, to })
            }
            _ => {
                let num = s.parse().map_err(|_| ())?;

                Ok(Append(num))
            }
        }
    }
}

impl Button {
    fn apply(&self, mut value: u64) -> u64 {
        match self {
            Bksp => value / 10,
            Oct => {
                let mut result = 0;
                let mut multiplier = 1;

                while value > 0 {
                    let digit = value & 7;
                    result += digit * multiplier;
                    multiplier *= 10;
                    value >>= 3;
                }

                result
            }
            Append(num) => value * 10 + num,
            Mul(num) => value * num,
            Div(num) => value / num,
            Replace { from, to } => {
                let mut result = 0;
                let mut multiplier = 1;

                if value == 0 && *from == 0 {
                    return *to;
                }

                while value > 0 {
                    let digit = value % 10;
                    if digit == *from {
                        result += to * multiplier;
                    } else {
                        result += digit * multiplier;
                    }
                    multiplier *= 10;
                    value /= 10;
                }

                result
            }
        }
    }
}

fn read_and_parse(path: &str) -> Vec<Button> {
    read_to_string(path)
        .expect("Failed to read input file")
        .split_whitespace()
        .map(|s| {
            s.strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect()
}

fn part1(buttons: &[Button]) -> u64 {
    let mut seen = [false; 1000];
    let mut result = 0;
    for i in buttons.iter() {
        for j in buttons.iter() {
            for k in buttons.iter() {
                let mut value = i.apply(0);
                value = j.apply(value);
                value = k.apply(value);
                if !seen[value as usize] {
                    seen[value as usize] = true;
                    result += value;
                }
            }
        }
    }

    result
}

fn part2(buttons: &[Button]) -> u64 {
    let mut seen = [false; 10000];
    let mut result = 0;
    let mut queue = VecDeque::with_capacity(1000);
    queue.push_back(0);
    seen[0] = true;

    while let Some(value) = queue.pop_front() {
        for button in buttons.iter() {
            let new_value = button.apply(value);
            if new_value < 10000 && !seen[new_value as usize] {
                seen[new_value as usize] = true;
                result += new_value;
                queue.push_back(new_value);
            }
        }
    }

    result
}

pub fn solve() -> SolutionPair {
    let buttons = read_and_parse("inputs/year2026/day05.txt");
    let sol1 = part1(&buttons);
    let sol2 = part2(&buttons);

    (Solution::from(sol1), Solution::from(sol2))
}
