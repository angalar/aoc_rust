use common::{Grid, Point, Solution, SolutionPair};
use std::collections::VecDeque;
use std::fs::read_to_string;
use std::mem::swap;

const DIRS: [Point; 4] = [
    Point { x: 0, y: 1 },
    Point { x: 1, y: 0 },
    Point { x: 0, y: -1 },
    Point { x: -1, y: 0 },
];

fn read_and_parse(path: &str) -> Grid<u8> {
    let input = read_to_string(path).expect("Failed to read input file");
    Grid::map_from_str(&input, |c| c as u8)
}

fn get_index(dir: Point) -> usize {
    (((dir.x | dir.y) & 2) | (dir.x & 1)) as usize
}

fn solve_both(maze: &Grid<u8>) -> (u64, usize) {
    let start = maze.find(&b'S').unwrap();
    let end = maze.find(&b'E').unwrap();
    let mut seen = Grid::new(maze.width(), maze.height(), [u64::MAX; 4]);
    let mut shift = VecDeque::new();
    let mut rotate = VecDeque::new();
    let mut best = u64::MAX;

    shift.push_back((start, Point::unit_east(), 0));
    seen[start][get_index(Point::unit_east())] = 0;

    while !shift.is_empty() {
        while let Some((pos, dir, cost)) = shift.pop_front() {
            if cost >= best {
                continue;
            }
            if pos == end {
                best = cost;
                continue;
            }

            for d in [dir, dir.clockwise(), dir.counter_clockwise()] {
                let next = pos + d;
                if maze[next] == b'#' {
                    continue;
                }
                let d_idx = get_index(d);
                if d == dir && cost + 1 < seen[next][d_idx] {
                    seen[next][d_idx] = cost + 1;
                    shift.push_back((next, d, cost + 1));
                } else if d != dir && cost + 1001 < seen[next][d_idx] {
                    seen[next][d_idx] = cost + 1001;
                    rotate.push_back((next, d, cost + 1001));
                }
            }
        }
        swap(&mut shift, &mut rotate);
    }
    let sol1 = best;

    let mut queue = VecDeque::new();
    let mut visited = Grid::new(maze.width(), maze.height(), false);

    for (dir, cost) in seen[end].iter().enumerate().map(|(i, &c)| (DIRS[i], c)) {
        if cost == best {
            queue.push_back((end, dir, cost));
        }
    }

    while let Some((pos, dir, cost)) = queue.pop_front() {
        visited[pos] = true;
        if pos == start {
            continue;
        }

        for d in [dir, dir.clockwise(), dir.counter_clockwise()] {
            let next = pos - dir;
            let next_cost = if d == dir {
                cost.wrapping_sub(1)
            } else {
                cost.wrapping_sub(1001)
            };
            let d_idx = get_index(d);
            if next_cost == seen[next][d_idx] {
                queue.push_back((next, d, next_cost));
                seen[next][d_idx] = u64::MAX;
            }
        }
    }

    let sol2 = visited.iter().filter(|&&v| v).count();

    (sol1, sol2)
}

pub fn solve() -> SolutionPair {
    let maze = read_and_parse("inputs/year2024/day16.txt");
    let (sol1, sol2) = solve_both(&maze);

    (Solution::from(sol1), Solution::from(sol2))
}
