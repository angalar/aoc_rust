use common::{Solution, SolutionPair};
use std::fs::read_to_string;

enum Instruction {
    Mul(u64, u64),
    Do,
    Dont,
}
use Instruction::*;

struct InstructionIter<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> InstructionIter<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, pos: 0 }
    }
}

impl<'a> Iterator for InstructionIter<'a> {
    type Item = Instruction;

    fn next(&mut self) -> Option<Self::Item> {
        while self.pos < self.input.len() {
            let slice = &self.input[self.pos..];

            if slice.starts_with(b"do()") {
                self.pos += 4;
                return Some(Do);
            }

            if slice.starts_with(b"don't()") {
                self.pos += 7;
                return Some(Dont);
            }

            if slice.starts_with(b"mul(") {
                let (mul, len) = get_mul(&slice[4..]);
                self.pos += 4 + len;
                if let Some((a, b)) = mul {
                    return Some(Mul(a, b));
                } else {
                    continue;
                }
            }
            self.pos += 1;
        }

        None
    }
}

fn get_mul(slice: &[u8]) -> (Option<(u64, u64)>, usize) {
    let mut skip = 0;
    let Some((a, len_a)) = get_num(&slice[skip..]) else {
        return (None, skip);
    };
    skip += len_a;
    if skip >= slice.len() - 1 || slice[skip] != b',' {
        return (None, skip);
    }
    skip += 1;
    let Some((b, len_b)) = get_num(&slice[skip..]) else {
        return (None, skip);
    };
    skip += len_b;
    if skip < slice.len() && slice[skip] == b')' {
        (Some((a, b)), skip + 1)
    } else {
        (None, skip)
    }
}

fn get_num(slice: &[u8]) -> Option<(u64, usize)> {
    slice
        .iter()
        .take_while(|&&c| c.is_ascii_digit())
        .fold(None, |acc, &c| {
            let digit = (c - b'0') as u64;
            match acc {
                Some((num, len)) => Some((num * 10 + digit, len + 1)),
                None => Some((digit, 1)),
            }
        })
}

fn part1(input: &str) -> u64 {
    InstructionIter::new(input.as_bytes())
        .map(|instr| if let Mul(a, b) = instr { a * b } else { 0 })
        .sum()
}

fn part2(input: &str) -> u64 {
    let mut mul_do = true;
    let mut sum = 0;

    for instr in InstructionIter::new(input.as_bytes()) {
        match instr {
            Do => mul_do = true,
            Dont => mul_do = false,
            Mul(a, b) if mul_do => sum += a * b,
            _ => {}
        }
    }

    sum
}

pub fn solve() -> SolutionPair {
    let input = read_to_string("inputs/year2024/day03.txt").expect("Failed to read input file");
    let sol1 = part1(&input);
    let sol2 = part2(&input);

    (Solution::from(sol1), Solution::from(sol2))
}
