use common::{Point2, Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::fs::read_to_string;

const WIDTH: i32 = 101;
const HEIGHT: i32 = 103;
const W_HALF: i32 = WIDTH / 2;
const H_HALF: i32 = HEIGHT / 2;
const INVERSE: i32 = 51;

struct Robot {
    pos: Point2<i32>,
    vel: Point2<i32>,
}

impl Robot {
    fn new((x, y, vx, vy): (i32, i32, i32, i32)) -> Self {
        Self {
            pos: Point2::new(x, y),
            vel: Point2::new(vx, vy),
        }
    }
    fn pos_at(&self, t: i32) -> Point2<i32> {
        let mut r = self.pos + self.vel * t;
        r.x = r.x.rem_euclid(WIDTH);
        r.y = r.y.rem_euclid(HEIGHT);

        r
    }
}

fn read_and_parse(path: &str) -> Vec<Robot> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_signed()
        .map(|n| n as i32)
        .tuples()
        .map(Robot::new)
        .collect()
}

fn get_factor(robots: &[Robot], t: i32) -> usize {
    let mut counts = [0usize; 4];

    for r in robots {
        let p = r.pos_at(t);
        match (p.x, p.y) {
            (W_HALF, _) | (_, H_HALF) => {}
            (0..W_HALF, 0..H_HALF) => counts[0] += 1,
            (W_HALF.., 0..H_HALF) => counts[1] += 1,
            (0..W_HALF, H_HALF..) => counts[2] += 1,
            (W_HALF.., H_HALF..) => counts[3] += 1,
            _ => unreachable!(),
        }
    }

    counts.into_iter().product()
}

fn crt(x: i32, y: i32) -> i32 {
    let k = ((y - x) * INVERSE).rem_euclid(HEIGHT);
    x + k * WIDTH
}

fn part1(robots: &[Robot]) -> usize {
    get_factor(robots, 100)
}

fn part2(robots: &[Robot]) -> i32 {
    let t_x = (0..WIDTH)
        .map(|t| {
            let v = robots
                .iter()
                .map(|r| {
                    let p = r.pos_at(t).x - W_HALF;
                    p * p
                })
                .sum::<i32>();

            (v, t)
        })
        .min_by_key(|(v, _)| *v)
        .unwrap()
        .1;

    let t_y = (0..HEIGHT)
        .map(|t| {
            let v = robots
                .iter()
                .map(|r| {
                    let p = r.pos_at(t).y - H_HALF;
                    p * p
                })
                .sum::<i32>();

            (v, t)
        })
        .min_by_key(|(v, _)| *v)
        .unwrap()
        .1;

    crt(t_x, t_y)
}

pub fn solve() -> SolutionPair {
    let robots = read_and_parse("inputs/year2024/day14.txt");
    let sol1 = part1(&robots);
    let sol2 = part2(&robots);

    (Solution::from(sol1), Solution::from(sol2))
}
