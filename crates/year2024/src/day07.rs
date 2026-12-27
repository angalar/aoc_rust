use common::{Solution, SolutionPair, StrExt};
use std::fs::read_to_string;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add,
    Mul,
    Concat,
}
use Operation::*;

impl Operation {
    fn inverse(&self, a: u64, b: u64) -> Option<u64> {
        match self {
            Add => Some(a.checked_sub(b)?),
            Mul => {
                if a.is_multiple_of(b) {
                    Some(a / b)
                } else {
                    None
                }
            }
            Concat => {
                let div = get_div(b);
                if a % div == b { Some(a / div) } else { None }
            }
        }
    }
}

fn get_div(n: u64) -> u64 {
    match n {
        0..10 => 10,
        10..100 => 100,
        100..1000 => 1000,
        _ => 10000,
    }
}

fn has_solution(
    target: u64,
    numbers: &[u64],
    ops: &[Operation],
    stack: &mut Vec<(usize, usize, u64)>,
) -> bool {
    stack.clear();
    let op_len = ops.len();
    let mut index = numbers.len() - 1;
    let mut op_index = 0;
    let mut current = target;

    loop {
        if index == 0 && current == numbers[0] {
            return true;
        }

        if index == 0 || op_index >= op_len {
            if let Some((prev_index, prev_op_index, prev_current)) = stack.pop() {
                index = prev_index;
                op_index = prev_op_index + 1;
                current = prev_current;
            } else {
                return false;
            }
        } else {
            let op = ops[op_index];
            if let Some(next_current) = op.inverse(current, numbers[index]) {
                stack.push((index, op_index, current));
                current = next_current;
                index -= 1;
                op_index = 0;
            } else {
                op_index += 1;
            }
        }
    }
}

fn read_and_parse(path: &str) -> Vec<(u64, Vec<u64>)> {
    read_to_string(path)
        .expect("Failed to read input file")
        .lines()
        .map(|line| {
            let mut iter = line.iter_unsigned();
            (iter.next().unwrap(), iter.collect())
        })
        .collect()
}

fn solve_both(equations: &[(u64, Vec<u64>)]) -> (u64, u64) {
    let mut sol1 = 0;
    let mut sol2 = 0;
    let mut stack = Vec::new();

    for (target, numbers) in equations {
        if has_solution(*target, numbers, &[Add, Mul], &mut stack) {
            sol1 += target;
            sol2 += target;
        } else if has_solution(*target, numbers, &[Add, Mul, Concat], &mut stack) {
            sol2 += target;
        }
    }

    (sol1, sol2)
}

pub fn solve() -> SolutionPair {
    let equations = read_and_parse("inputs/year2024/day07.txt");
    let (sol1, sol2) = solve_both(&equations);

    (Solution::from(sol1), Solution::from(sol2))
}
