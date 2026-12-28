use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Grid<u8> {
    let input = read_to_string(path).expect("Failed to read input file");
    Grid::map_from_str(&input, |c| c as u8 - b'0')
}

fn get_trailheads(
    map: &Grid<u8>,
    start: Point,
    stack: &mut Vec<(Point, u8)>,
    visited: &mut Grid<u16>,
    stamp: u16,
) -> (usize, usize) {
    let mut count1 = 0;
    let mut count2 = 0;
    stack.push((start, 0));

    while let Some((pos, h)) = stack.pop() {
        if h == 9 {
            count2 += 1;
            if visited[pos] != stamp {
                count1 += 1;
                visited[pos] = stamp;
            }
        } else {
            for neighbor in pos.neighbors4_in_bounds(map.width(), map.height()) {
                if h + 1 == map[neighbor] {
                    stack.push((neighbor, h + 1));
                }
            }
        }
    }

    (count1, count2)
}

pub fn solve() -> SolutionPair {
    let map = read_and_parse("inputs/year2024/day10.txt");
    let mut visited = Grid::new(map.width(), map.height(), 0);
    let mut stack = Vec::new();

    let (sol1, sol2) = (1..)
        .zip(map.enumerate().filter(|&(_, &h)| h == 0))
        .map(|(stamp, (pos, _))| get_trailheads(&map, pos, &mut stack, &mut visited, stamp))
        .fold((0, 0), |(acc1, acc2), (c1, c2)| (acc1 + c1, acc2 + c2));

    (Solution::from(sol1), Solution::from(sol2))
}
