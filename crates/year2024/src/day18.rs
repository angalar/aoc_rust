use common::{Grid, Point, Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::collections::VecDeque;
use std::fs::read_to_string;

const END: Point = Point { x: 70, y: 70 };
const START: Point = Point { x: 0, y: 0 };

fn read_and_parse(path: &str) -> Vec<Point> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .map(|n| n as i16)
        .tuples()
        .map(|(x, y)| Point::new(x, y))
        .collect()
}

fn bfs(
    grid: &Grid<u16>,
    taken: u16,
    queue: &mut VecDeque<(Point, u16)>,
    seen: &mut Grid<bool>,
) -> Option<u16> {
    seen.fill(false);
    queue.clear();
    queue.push_back((START, 0));

    while let Some((pos, dist)) = queue.pop_front() {
        if pos == END {
            return Some(dist);
        }

        for neighbor in pos.neighbors4() {
            if let Some(&v) = grid.get(neighbor)
                && v >= taken
                && !seen[neighbor]
            {
                seen[neighbor] = true;
                queue.push_back((neighbor, dist + 1));
            }
        }
    }

    None
}

fn part1(grid: &Grid<u16>, queue: &mut VecDeque<(Point, u16)>, seen: &mut Grid<bool>) -> u16 {
    bfs(grid, 1024, queue, seen).unwrap()
}

fn part2(
    grid: &Grid<u16>,
    bytes: &[Point],
    queue: &mut VecDeque<(Point, u16)>,
    seen: &mut Grid<bool>,
) -> String {
    let mut left = 1024;
    let mut right = bytes.len() as u16;

    while left < right {
        let mid = left + (right - left) / 2;

        if bfs(grid, mid, queue, seen).is_some() {
            left = mid + 1;
        } else {
            right = mid;
        }
    }

    format!(
        "{},{}",
        bytes[left as usize - 1].x,
        bytes[left as usize - 1].y
    )
}

pub fn solve() -> SolutionPair {
    let bytes = read_and_parse("inputs/year2024/day18.txt");
    let mut grid = Grid::new(71, 71, u16::MAX);
    for (i, point) in bytes.iter().enumerate() {
        grid[*point] = i as u16;
    }
    let mut seen = Grid::new(grid.width(), grid.height(), false);
    let mut queue = VecDeque::new();
    let sol1 = part1(&grid, &mut queue, &mut seen);
    let sol2 = part2(&grid, &bytes, &mut queue, &mut seen);

    (Solution::from(sol1), Solution::from(sol2))
}
