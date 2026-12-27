use common::{Solution, SolutionPair};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Vec<u8> {
    read_to_string(path)
        .expect("Failed to read input file")
        .trim()
        .bytes()
        .map(|b| b - b'0')
        .collect()
}

struct Pointer<'a> {
    disk: &'a [u8],
    pos: usize,
    idx: u64,
    count: u8,
    is_head: bool,
}

impl<'a> Pointer<'a> {
    fn new(disk: &'a [u8], is_head: bool) -> Self {
        let pos = if is_head { 0 } else { disk.len() - 1 };
        let idx = if is_head { 0 } else { (disk.len() / 2) as u64 };
        let count = disk[pos];
        Pointer {
            disk,
            pos,
            idx,
            count,
            is_head,
        }
    }
    fn next(&mut self) {
        if self.is_head {
            if self.pos & 1 == 0 {
                self.idx += 1;
            }
            self.pos += 1;
            self.count = self.disk[self.pos];
        } else {
            self.pos -= 2;
            self.idx -= 1;
            self.count = self.disk[self.pos];
        }
    }
    fn get_value(&mut self, step: &mut u64, amount: Option<u8>) -> u64 {
        let amount = amount.unwrap_or(self.count) as u64;
        let result = (2 * *step + amount - 1) * amount * self.idx / 2;
        *step += amount;
        self.decrease_count(amount as u8);

        result
    }
    fn decrease_count(&mut self, amount: u8) {
        if self.count == amount {
            self.next();
        } else {
            self.count -= amount;
        }
    }
}

fn part1(disk: &[u8]) -> u64 {
    let mut head = Pointer::new(disk, true);
    let mut tail = Pointer::new(disk, false);
    let mut sum = 0;
    let mut step = 0;

    while head.pos < tail.pos {
        if head.pos & 1 == 0 {
            sum += head.get_value(&mut step, None);
        } else {
            if head.count >= tail.count {
                head.decrease_count(tail.count);
                sum += tail.get_value(&mut step, None);
            } else {
                sum += tail.get_value(&mut step, Some(head.count));
                head.next();
            }
        }
    }

    if head.pos == tail.pos && tail.count > 0 {
        sum += tail.get_value(&mut step, None);
    }

    sum
}

fn part2(disk: &[u8]) -> u64 {
    let mut spaces = [const { BinaryHeap::<Reverse<(u64, usize)>>::new() }; 10];

    let mut step = 0;
    let mut sum = 0;

    for (i, &count) in disk.iter().enumerate() {
        let idx = (i / 2) as u64;
        let amount = count as u64;
        if i & 1 == 1 && count > 0 {
            spaces[count as usize].push(Reverse((step, i)));
        } else {
            sum += (2 * step + amount - 1) * amount * idx / 2;
        }
        step += amount;
    }

    for (i, &count) in disk.iter().enumerate().rev().step_by(2) {
        step -= count as u64 + disk.get(i + 1).copied().unwrap_or(0) as u64;
        let idx = (i / 2) as u64;
        let mut len = count as usize;
        let mut space = u64::MAX;

        for (l, s) in spaces.iter().enumerate().skip(len) {
            if let Some(&Reverse((pos, s_idx))) = s.peek()
                && s_idx < i
                && pos < space
            {
                space = pos;
                len = l;
            }
        }

        if space != u64::MAX {
            let Reverse((_, s_idx)) = spaces[len].pop().unwrap();
            let amount = count as u64;
            sum -= (step - space) * amount * idx;
            if len > amount as usize {
                spaces[len - amount as usize].push(Reverse((space + amount, s_idx)));
            }
        }
    }

    sum
}

pub fn solve() -> SolutionPair {
    let disk = read_and_parse("inputs/year2024/day09.txt");
    let sol1 = part1(&disk);
    let sol2 = part2(&disk);

    (Solution::from(sol1), Solution::from(sol2))
}
