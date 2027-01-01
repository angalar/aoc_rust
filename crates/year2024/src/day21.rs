use common::{Point, Solution, SolutionPair};
use rustc_hash::FxHashMap;
use std::fs::read_to_string;

const ZERO: Point = Point { x: 0, y: 0 };

fn read_and_parse(path: &str) -> Vec<&str> {
    let input = Box::leak(Box::new(
        read_to_string(path).expect("Failed to read input file"),
    ));

    input.lines().collect()
}

#[derive(Clone, Copy)]
enum KeyBoard {
    Numeric,
    Arrow,
}
use KeyBoard::*;

impl KeyBoard {
    fn get_point(&self, key: char) -> Point {
        match self {
            Numeric => match key {
                '7' => Point::new(0, 0),
                '8' => Point::new(1, 0),
                '9' => Point::new(2, 0),
                '4' => Point::new(0, 1),
                '5' => Point::new(1, 1),
                '6' => Point::new(2, 1),
                '1' => Point::new(0, 2),
                '2' => Point::new(1, 2),
                '3' => Point::new(2, 2),
                '0' => Point::new(1, 3),
                'A' => Point::new(2, 3),
                _ => panic!("Invalid key for Numeric keyboard"),
            },
            Arrow => match key {
                '^' => Point::new(1, 0),
                'A' => Point::new(2, 0),
                '<' => Point::new(0, 1),
                'v' => Point::new(1, 1),
                '>' => Point::new(2, 1),
                _ => panic!("Invalid key for Arrow keyboard"),
            },
        }
    }
    fn get_gap(&self) -> Point {
        match self {
            Numeric => Point::new(0, 3),
            Arrow => Point::new(0, 0),
        }
    }
    fn step_to_key(step: Point) -> Option<char> {
        match step {
            Point { x: 0, y: -1 } => Some('^'),
            Point { x: 0, y: 1 } => Some('v'),
            Point { x: -1, y: 0 } => Some('<'),
            Point { x: 1, y: 0 } => Some('>'),
            _ => None,
        }
    }
    fn get_sequence(&self, start: char, end: char) -> impl Iterator<Item = char> + '_ {
        let s_pos = self.get_point(start);
        let e_pos = self.get_point(end);
        let delta = e_pos - s_pos;
        let mut first = delta;
        first.x = 0;
        let mut second = delta;
        second.y = 0;

        if delta.x < 0 {
            (first, second) = (second, first);
        }
        if s_pos + first == self.get_gap() {
            (first, second) = (second, first);
        }
        let mut finished = false;
        std::iter::from_fn(move || {
            if finished {
                return None;
            }
            if first != ZERO {
                let step = Point::new(first.x.signum(), first.y.signum());
                first -= step;
                return KeyBoard::step_to_key(step);
            }
            if second != ZERO {
                let step = Point::new(second.x.signum(), second.y.signum());
                second -= step;
                KeyBoard::step_to_key(step)
            } else {
                finished = true;
                Some('A')
            }
        })
    }
}

struct Robot {
    keyboard: KeyBoard,
    memo: FxHashMap<(char, char), usize>,
}

impl Robot {
    fn new(keyboard: KeyBoard) -> Self {
        let size = match keyboard {
            Numeric => 121,
            Arrow => 25,
        };
        Robot {
            keyboard,
            memo: FxHashMap::with_capacity_and_hasher(size, Default::default()),
        }
    }
    fn move_to(&mut self, start: char, end: char, robots: &mut [Robot]) -> usize {
        if let Some(&count) = self.memo.get(&(start, end)) {
            return count;
        }
        if robots.is_empty() {
            let count = self.keyboard.get_sequence(start, end).count();
            self.memo.insert((start, end), count);
            return count;
        }

        let mut count = 0;
        let (control, rest) = robots.split_first_mut().unwrap();
        let mut pos = 'A';
        for step in self.keyboard.get_sequence(start, end) {
            count += control.move_to(pos, step, rest);
            pos = step;
        }

        self.memo.insert((start, end), count);
        count
    }
}

fn enter_codes(codes: &[&str], r_count: usize) -> usize {
    let mut door = Robot::new(Numeric);
    let mut robots: Vec<Robot> = (0..r_count).map(|_| Robot::new(Arrow)).collect();
    let mut result = 0;

    for code in codes {
        let val: usize = code[..code.len() - 1].parse().unwrap();
        let mut pos = 'A';
        let mut count = 0;
        for key in code.chars() {
            count += door.move_to(pos, key, &mut robots);
            pos = key;
        }
        result += count * val;
    }

    result
}

fn part1(codes: &[&str]) -> usize {
    enter_codes(codes, 2)
}

fn part2(codes: &[&str]) -> usize {
    enter_codes(codes, 25)
}

pub fn solve() -> SolutionPair {
    let codes = read_and_parse("inputs/year2024/day21.txt");
    let sol1 = part1(&codes);
    let sol2 = part2(&codes);

    (Solution::from(sol1), Solution::from(sol2))
}
