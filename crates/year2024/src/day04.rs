use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

const DIRS: [Point; 8] = [
    Point::new(-1, -1),
    Point::new(-1, 0),
    Point::new(-1, 1),
    Point::new(0, -1),
    Point::new(0, 1),
    Point::new(1, -1),
    Point::new(1, 0),
    Point::new(1, 1),
];

fn read_and_parse(path: &str) -> Grid<u8> {
    let input = read_to_string(path).expect("Failed to read input file");

    Grid::map_from_str(&input, |c| c as u8)
}

fn xmas_in_dir(grid: &Grid<u8>, pos: Point, dir: Point) -> bool {
    let m = grid.get(pos + dir);
    let a = grid.get(pos + dir * 2);
    let s = grid.get(pos + dir * 3);

    matches!((m, a, s), (Some(b'M'), Some(b'A'), Some(b'S')))
}

fn x_mas(grid: &Grid<u8>, pos: Point) -> bool {
    let a = grid.get(pos.north().east());
    let b = grid.get(pos.south().west());
    let c = grid.get(pos.north().west());
    let d = grid.get(pos.south().east());

    let first = matches!((a, b), (Some(b'M'), Some(b'S')) | (Some(b'S'), Some(b'M')));
    let second = matches!((c, d), (Some(b'M'), Some(b'S')) | (Some(b'S'), Some(b'M')));

    first && second
}

fn part1(grid: &Grid<u8>) -> usize {
    grid.enumerate()
        .filter(|&(_, &c)| c == b'X')
        .map(|(pos, _)| {
            DIRS.iter()
                .filter(|&&dir| xmas_in_dir(grid, pos, dir))
                .count()
        })
        .sum()
}

fn part2(grid: &Grid<u8>) -> usize {
    grid.enumerate()
        .filter(|&(pos, &c)| c == b'A' && x_mas(grid, pos))
        .count()
}

pub fn solve() -> SolutionPair {
    let grid = read_and_parse("inputs/year2024/day04.txt");
    let sol1 = part1(&grid);
    let sol2 = part2(&grid);

    (Solution::from(sol1), Solution::from(sol2))
}
