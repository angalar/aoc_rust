use common::{Solution, SolutionPair, StrExt};
use rustc_hash::FxHashMap;
use std::fs::read_to_string;

#[derive(Debug, Clone, Copy)]
struct StackFrame {
    stone: u64,
    state: u8,
    depth: u8,
    count: usize,
}

impl StackFrame {
    fn new(stone: u64, depth: u8) -> Self {
        StackFrame {
            stone,
            state: 0,
            depth,
            count: 0,
        }
    }
    fn next(&mut self) -> Option<Self> {
        let (left, right) = next_stones(self.stone);
        match (self.state, right) {
            (0, _) => {
                self.state = 1;
                Some(StackFrame::new(left, self.depth - 1))
            }
            (1, Some(right)) => {
                self.state = 2;
                Some(StackFrame::new(right, self.depth - 1))
            }
            _ => None,
        }
    }
    fn add_count(&mut self, count: usize) {
        self.count += count;
    }
    fn get_count(&self) -> usize {
        self.count
    }
    fn write_to_map(&self, map: &mut FxHashMap<(u64, u8), usize>) {
        let key = (self.stone, self.depth);
        map.insert(key, self.count);
    }
    fn read_from_map(&self, map: &FxHashMap<(u64, u8), usize>) -> Option<usize> {
        let key = (self.stone, self.depth);
        map.get(&key).copied()
    }
}

fn read_and_parse(path: &str) -> Vec<u64> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .collect()
}

fn next_stones(stone: u64) -> (u64, Option<u64>) {
    if stone == 0 {
        return (1, None);
    }
    let num_count = stone.ilog10() + 1;
    if num_count & 1 == 0 {
        let divisor = 10u64.pow(num_count / 2);
        (stone / divisor, Some(stone % divisor))
    } else {
        (stone * 2024, None)
    }
}

fn dfs(stone: u64, max_depth: u8, seen: &mut FxHashMap<(u64, u8), usize>) -> usize {
    let mut stack = Vec::with_capacity(max_depth as usize);
    let mut frame = StackFrame::new(stone, max_depth);

    loop {
        if frame.depth == 0 {
            frame.add_count(1);
        } else {
            if let Some(next) = frame.next() {
                if let Some(count) = next.read_from_map(seen) {
                    frame.add_count(count);
                } else {
                    stack.push(frame);
                    frame = next;
                }
                continue;
            }
        }

        frame.write_to_map(seen);
        if let Some(mut prev) = stack.pop() {
            prev.add_count(frame.get_count());
            frame = prev;
        } else {
            return frame.get_count();
        }
    }
}

fn solve_both(stones: &[u64]) -> (usize, usize) {
    let mut seen = FxHashMap::default();
    let sol1 = stones.iter().map(|&stone| dfs(stone, 25, &mut seen)).sum();
    let sol2 = stones.iter().map(|&stone| dfs(stone, 75, &mut seen)).sum();

    (sol1, sol2)
}

pub fn solve() -> SolutionPair {
    let stones = read_and_parse("inputs/year2024/day11.txt");
    let (sol1, sol2) = solve_both(&stones);

    (Solution::from(sol1), Solution::from(sol2))
}
