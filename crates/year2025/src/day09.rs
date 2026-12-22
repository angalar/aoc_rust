use common::{Point2, Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::fs::read_to_string;

type Point = Point2<i32>;

struct Rectangle {
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
}

impl Rectangle {
    fn new(a: Point, b: Point) -> Self {
        Rectangle {
            min_x: a.x.min(b.x),
            max_x: a.x.max(b.x),
            min_y: a.y.min(b.y),
            max_y: a.y.max(b.y),
        }
    }
    fn area(&self) -> u64 {
        ((self.max_x - self.min_x + 1) as u64) * ((self.max_y - self.min_y + 1) as u64)
    }
    fn exceeds_rectangle(&self, other: &Rectangle) -> bool {
        self.min_x < other.max_x
            && self.max_x > other.min_x
            && self.min_y < other.max_y
            && self.max_y > other.min_y
    }
}

fn read_and_parse(path: &str) -> Vec<Point> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .tuples()
        .map(|(x, y)| Point::new(x as i32, y as i32))
        .collect()
}

fn solve_both(points: &[Point]) -> (u64, u64) {
    let mut edges: Vec<_> = points
        .windows(2)
        .map(|w| Rectangle::new(w[0], w[1]))
        .collect();
    edges.push(Rectangle::new(
        *points.first().unwrap(),
        *points.last().unwrap(),
    ));
    edges.sort_by_key(|r| std::cmp::Reverse(r.area()));

    (0..points.len() - 1)
        .flat_map(|i| (i + 2..points.len()).map(move |j| Rectangle::new(points[i], points[j])))
        .fold((0, 0), |(acc1, acc2), rect| {
            let area = rect.area();
            let new_acc1 = acc1.max(area);
            if area <= acc2 {
                (new_acc1, acc2)
            } else if edges.iter().all(|e| !rect.exceeds_rectangle(e)) {
                (new_acc1, area)
            } else {
                (new_acc1, acc2)
            }
        })
}

pub fn solve() -> SolutionPair {
    let points = read_and_parse("inputs/year2025/day09.txt");
    let (sol1, sol2) = solve_both(&points);

    (Solution::from(sol1), Solution::from(sol2))
}
