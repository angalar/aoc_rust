use common::{Solution, SolutionPair};
use std::fs::read_to_string;

fn color_to_i8(color: u8) -> i8 {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Invalid color"),
    }
}

fn distance(a: i8, b: i8) -> u32 {
    (b - a - 1).rem_euclid(6) as u32 + 1
}

fn find_last_color(path: &[i8]) -> usize {
    let mut last_color = 6;
    for &color in path.iter() {
        if color != 0 && color < last_color {
            last_color = color;
        }
        if color == 1 {
            break;
        }
    }

    last_color as usize
}

fn read_and_parse(path: &str) -> Vec<i8> {
    read_to_string(path)
        .expect("Failed to read input file")
        .trim()
        .bytes()
        .map(color_to_i8)
        .collect()
}

fn part1(path: &[i8]) -> u32 {
    let path_dist: u32 = path.windows(2).map(|w| distance(w[0], w[1])).sum();

    distance(0, path[0]) + path_dist
}

fn part2(path: &[i8]) -> usize {
    6 * (path.len() - 1) + find_last_color(path)
}

pub fn solve() -> SolutionPair {
    let path = read_and_parse("inputs/year2026/day02.txt");
    let sol1 = part1(&path);
    let sol2 = part2(&path);

    (Solution::from(sol1), Solution::from(sol2))
}
