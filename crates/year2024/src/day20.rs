use common::{Grid, Point, Solution, SolutionPair};
use rayon::prelude::*;
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Vec<Point> {
    let input = read_to_string(path).expect("Failed to read input file");
    let grid = Grid::map_from_str(&input, |c| c as u8);
    let mut pos = grid.find(&b'S').unwrap();
    let mut path = Vec::new();

    path.push(pos);

    while grid[pos] != b'E' {
        for neighbor in pos.neighbors4() {
            if grid[neighbor] != b'#' && path[path.len().saturating_sub(2)] != neighbor {
                pos = neighbor;
                path.push(pos);
                break;
            }
        }
    }

    path
}

fn solve_both(path: &[Point]) -> (usize, usize) {
    (0..path.len() - 100)
        .into_par_iter()
        .map(|i| {
            let mut c1 = 0;
            let mut c2 = 0;
            let mut j = i + 100;
            let start = path[i];

            while j < path.len() {
                let dist = start.manhattan_distance(path[j]) as usize;
                if dist > 20 {
                    j += dist - 20;
                    continue;
                }
                let cond = i + 100 + dist <= j;
                c1 += usize::from(cond && dist == 2);
                c2 += usize::from(cond);

                j += 1;
            }

            (c1, c2)
        })
        .reduce(|| (0, 0), |(a1, a2), (b1, b2)| (a1 + b1, a2 + b2))
}

pub fn solve() -> SolutionPair {
    let path = read_and_parse("inputs/year2024/day20.txt");
    let (sol1, sol2) = solve_both(&path);

    (Solution::from(sol1), Solution::from(sol2))
}
