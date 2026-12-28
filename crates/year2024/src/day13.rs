use common::{Point2, Solution, SolutionPair, StrExt, lcm};
use itertools::Itertools;
use std::fs::read_to_string;

struct Machine {
    a: Point2<i64>,
    b: Point2<i64>,
    prize: Point2<i64>,
}

impl Machine {
    fn solve(&self, add: i64) -> Option<i64> {
        let det = self.a.x * self.b.y - self.a.y * self.b.x;
        let px = self.prize.x + add;
        let py = self.prize.y + add;

        let num_a = px * self.b.y - py * self.b.x;
        let num_b = self.a.x * py - self.a.y * px;

        if num_a % det != 0 || num_b % det != 0 {
            return None;
        }

        let x = num_a / det;
        let y = num_b / det;

        if x < 0 || y < 0 {
            None
        } else {
            Some(3 * x + y)
        }
    }
}

fn read_and_parse(path: &str) -> Vec<Machine> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .tuples()
        .map(|(a, b)| Point2::new(a as i64, b as i64))
        .tuples()
        .map(|(a, b, prize)| Machine { a, b, prize })
        .collect()
}

fn part1(machines: &[Machine]) -> i64 {
    machines.iter().filter_map(|machine| machine.solve(0)).sum()
}

fn part2(machines: &[Machine]) -> i64 {
    machines
        .iter()
        .filter_map(|machine| machine.solve(10000000000000))
        .sum()
}

pub fn solve() -> SolutionPair {
    let machines = read_and_parse("inputs/year2024/day13.txt");
    let sol1 = part1(&machines);
    let sol2 = part2(&machines);

    (Solution::from(sol1), Solution::from(sol2))
}
