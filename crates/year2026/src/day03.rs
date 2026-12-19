use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Field {
    Empty,
    Tree,
}
use Field::*;

impl Field {
    fn from_char(c: char) -> Field {
        match c {
            '.' => Empty,
            '#' => Tree,
            _ => panic!("Invalid character: {}", c),
        }
    }
}

fn have_square(p1: Point, p2: Point, forest: &Grid<Field>) -> bool {
    let dx = p2.x - p1.x;
    let dy = p1.y - p2.y;
    let delta = Point::new(dy, dx);
    let p3 = p1 + delta;
    if !matches!(forest.get(p3), Some(Tree)) {
        return false;
    }
    let p4 = p2 + delta;

    matches!(forest.get(p4), Some(Tree))
}

fn solve_both(forest: &Grid<Field>) -> (u32, u32) {
    let trees: Vec<Point> = forest
        .enumerate()
        .filter(|&(_, &f)| f == Tree)
        .map(|(p, _)| p)
        .collect();
    let mut count1 = 0;
    let mut count2 = 0;

    for i in 0..trees.len() {
        let p1 = trees[i];
        for j in (i + 1)..trees.len() {
            let p2 = trees[j];
            if p2.x > p1.x {
                let is_square = have_square(p1, p2, forest);
                count1 += u32::from(is_square && p1.y == p2.y);
                count2 += u32::from(is_square);
            }
        }
    }

    (count1, count2)
}

fn read_and_parse(path: &str) -> Grid<Field> {
    let input = read_to_string(path).expect("Failed to read input file");
    Grid::<Field>::map_from_str(&input, Field::from_char)
}

pub fn solve() -> SolutionPair {
    let forest = read_and_parse("inputs/year2026/day03.txt");
    let (sol1, sol2) = solve_both(&forest);

    (Solution::from(sol1), Solution::from(sol2))
}
