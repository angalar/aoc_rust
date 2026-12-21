use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Roll(u8),
}
use Cell::*;

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Empty,
            '@' => Roll(0),
            _ => panic!("Invalid cell character: {}", c),
        }
    }
}

fn read_and_parse(path: &str) -> Grid<Cell> {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut grid = Grid::map_from_str(&input, Cell::from_char);

    for pos in grid.points() {
        if grid[pos] == Roll(0) {
            let mut count = 0;
            for neighbor in pos.neighbors8_in_bounds(grid.width(), grid.height()) {
                if let Roll(_) = grid[neighbor] {
                    count += 1;
                }
            }
            grid[pos] = Roll(count);
        }
    }

    grid
}

fn part1(grid: &Grid<Cell>) -> usize {
    grid.enumerate()
        .filter(|(_, cell)| matches!(*cell, Roll(n) if *n < 4))
        .count()
}

fn part2(grid: &mut Grid<Cell>) -> usize {
    let mut stack = Vec::new();
    let mut count = 0;

    for pos in grid.points() {
        if let Roll(n) = grid[pos]
            && n < 4
        {
            stack.push(pos);
            count += 1;
            grid[pos] = Cell::Empty;
        }
    }

    while let Some(pos) = stack.pop() {
        for neighbor in pos.neighbors8_in_bounds(grid.width(), grid.height()) {
            if let Roll(ref mut n) = grid[neighbor] {
                *n -= 1;
                if *n < 4 {
                    stack.push(neighbor);
                    count += 1;
                    grid[neighbor] = Cell::Empty;
                }
            }
        }
    }

    count
}

pub fn solve() -> SolutionPair {
    let mut grid = read_and_parse("inputs/year2025/day04.txt");
    let sol1 = part1(&grid);
    let sol2 = part2(&mut grid);

    (Solution::from(sol1), Solution::from(sol2))
}
