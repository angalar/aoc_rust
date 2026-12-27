use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> ([Vec<Point>; 75], usize, usize) {
    let mut data = [const { Vec::new() }; 75];
    let input = read_to_string(path).expect("Failed to read input file");
    let width = input.lines().next().unwrap().len();
    let height = input.lines().count();

    for (y, line) in input.lines().enumerate() {
        for (x, b) in line.bytes().enumerate().filter(|(_, b)| *b != b'.') {
            let point = Point::new(x as i16, y as i16);
            let idx = (b - b'0') as usize;
            data[idx].push(point);
        }
    }

    (data, width, height)
}

fn part1(data: &[Vec<Point>; 75], width: usize, height: usize) -> usize {
    let mut antinodes = Grid::new(width, height, false);
    for points in data.iter().filter(|points| points.len() > 1) {
        for (i, &point) in points.iter().enumerate().take(points.len() - 1) {
            for &other in &points[i + 1..] {
                let diff = other - point;
                if let Some(v) = antinodes.get_mut(other + diff) {
                    *v = true;
                }
                if let Some(v) = antinodes.get_mut(point - diff) {
                    *v = true;
                }
            }
        }
    }

    antinodes.iter().filter(|&&v| v).count()
}

fn part2(data: &[Vec<Point>; 75], width: usize, height: usize) -> usize {
    let mut antinodes = Grid::new(width, height, false);
    for points in data.iter().filter(|points| points.len() > 1) {
        for (i, &point) in points.iter().enumerate() {
            antinodes[point] = true;
            for &other in &points[i + 1..] {
                let step = other - point;
                let mut current = other + step;
                while let Some(next) = antinodes.get_mut(current) {
                    *next = true;
                    current += step;
                }
                current = point - step;
                while let Some(next) = antinodes.get_mut(current) {
                    *next = true;
                    current -= step;
                }
            }
        }
    }

    antinodes.iter().filter(|&&v| v).count()
}

pub fn solve() -> SolutionPair {
    let (data, width, height) = read_and_parse("inputs/year2024/day08.txt");
    let sol1 = part1(&data, width, height);
    let sol2 = part2(&data, width, height);

    (Solution::from(sol1), Solution::from(sol2))
}
