use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

const DIRS: [(Point, u8); 4] = [
    (Point { x: 0, y: -1 }, 0b1000),
    (Point { x: 1, y: 0 }, 0b0100),
    (Point { x: 0, y: 1 }, 0b0010),
    (Point { x: -1, y: 0 }, 0b0001),
];

const CORNERS: [(Point, u8); 4] = [
    (Point { x: -1, y: -1 }, 0b1001),
    (Point { x: 1, y: -1 }, 0b1100),
    (Point { x: 1, y: 1 }, 0b0110),
    (Point { x: -1, y: 1 }, 0b0011),
];

fn read_and_parse(path: &str) -> Grid<u8> {
    let input = read_to_string(path).expect("Failed to read input file");
    Grid::map_from_str(&input, |c| c as u8)
}

fn solve_both(garden: &Grid<u8>) -> (usize, usize) {
    let mut seen = Grid::new(garden.width(), garden.height(), false);
    let mut stack = Vec::new();
    let mut sol1 = 0;
    let mut sol2 = 0;

    for (start, &v) in garden.enumerate() {
        if seen[start] {
            continue;
        }
        let mut area = 0;
        let mut perimeter = 0;
        let mut corners = 0;

        stack.push(start);
        seen[start] = true;

        while let Some(pos) = stack.pop() {
            area += 1;
            let mut mask = 0;
            for (dir, dir_mask) in DIRS {
                let neighbor = pos + dir;
                if let Some(&val) = garden.get(neighbor) {
                    if val == v && !seen[neighbor] {
                        seen[neighbor] = true;
                        stack.push(neighbor);
                    } else if val != v {
                        perimeter += 1;
                        mask |= dir_mask;
                    }
                } else {
                    perimeter += 1;
                    mask |= dir_mask;
                }
            }
            corners += (mask & (mask << 1 | mask >> 3)).count_ones() as usize;
            for (dir, dir_mask) in CORNERS {
                if mask & dir_mask == 0
                    && let Some(&val) = garden.get(pos + dir)
                    && val != v
                {
                    corners += 1;
                }
            }
        }

        sol1 += area * perimeter;
        sol2 += area * corners;
    }

    (sol1, sol2)
}

pub fn solve() -> SolutionPair {
    let garden = read_and_parse("inputs/year2024/day12.txt");
    let (sol1, sol2) = solve_both(&garden);

    (Solution::from(sol1), Solution::from(sol2))
}
