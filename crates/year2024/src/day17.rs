use common::{Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::fs::read_to_string;

struct Computer {
    a: u64,
    b: u64,
    c: u64,
    ip: usize,
    program: Vec<u64>,
}

impl Computer {
    fn new(a: u64, program: Vec<u64>) -> Self {
        Self {
            a,
            b: 0,
            c: 0,
            ip: 0,
            program,
        }
    }
    fn reset(&mut self, a: u64) -> &mut Self {
        self.a = a;
        self.b = 0;
        self.c = 0;
        self.ip = 0;

        self
    }
    fn get_combo(&self, v: u64) -> u64 {
        match v {
            0..4 => v,
            4 => self.a,
            5 => self.b,
            6 => self.c,
            _ => panic!("Invalid combo value: {}", v),
        }
    }
    fn run(&mut self) -> Option<u64> {
        while self.ip < self.program.len() - 1 {
            let opcode = self.program[self.ip];
            let literal = self.program[self.ip + 1];
            match opcode {
                0 => self.a >>= self.get_combo(literal),
                1 => self.b ^= literal,
                2 => self.b = self.get_combo(literal) & 0b111,
                3 if self.a != 0 => {
                    self.ip = literal as usize;
                    continue;
                }
                4 => self.b ^= self.c,
                5 => {
                    self.ip += 2;
                    return Some(self.get_combo(literal) & 0b111);
                }
                6 => self.b = self.a >> self.get_combo(literal),
                7 => self.c = self.a >> self.get_combo(literal),
                _ => {}
            }

            self.ip += 2;
        }

        None
    }
}

fn read_and_parse(path: &str) -> Computer {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut iter = input.iter_unsigned();
    let reg: (u64, u64, u64) = iter.next_tuple().unwrap();
    let program = iter.collect();

    Computer::new(reg.0, program)
}

fn part1(computer: &mut Computer) -> String {
    let mut output = String::new();
    while let Some(value) = computer.run() {
        output.push_str(&format!("{},", value));
    }
    output.pop();

    output
}

fn part2(computer: &mut Computer) -> u64 {
    let mut stack = Vec::new();
    let mut index = computer.program.len() - 1;
    let mut a = 0;
    let mut state = 0;

    loop {
        if state > 7 {
            (index, state, a) = stack.pop().unwrap();
            state += 1;
            continue;
        }

        if computer.reset(a << 3 | state).run() == Some(computer.program[index]) {
            if index == 0 {
                return a << 3 | state;
            }
            stack.push((index, state, a));
            a = a << 3 | state;
            index -= 1;
            state = 0;
        } else {
            state += 1;
        }
    }
}

pub fn solve() -> SolutionPair {
    let mut computer = read_and_parse("inputs/year2024/day17.txt");
    let sol1 = part1(&mut computer);
    let sol2 = part2(&mut computer);

    (Solution::from(sol1), Solution::from(sol2))
}
