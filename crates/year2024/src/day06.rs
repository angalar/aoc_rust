use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

const END: Point = Point {
    x: i16::MAX,
    y: i16::MAX,
};

#[derive(Default, Clone, Copy)]
struct Jump {
    data: [Point; 4],
}

impl Jump {
    fn get(&self, dir: u8) -> Point {
        let idx = dir.trailing_zeros() as usize;
        self.data[idx]
    }
}

fn rotate_dir(point: Point) -> Point {
    Point {
        x: -point.y,
        y: point.x,
    }
}

fn dir_to_u8(point: Point) -> u8 {
    match point {
        Point { x: 0, y: -1 } => 1,
        Point { x: 1, y: 0 } => 2,
        Point { x: 0, y: 1 } => 4,
        Point { x: -1, y: 0 } => 8,
        _ => 0,
    }
}

fn get_jump_grid(grid: &Grid<u8>) -> Grid<Jump> {
    let w = grid.width();
    let h = grid.height();
    let mut jump_grid = Grid::new(w, h, Jump::default());

    for y in 0..h {
        let mut last_west = END;
        let mut last_east = END;
        for x in 0..w {
            let p_w = Point::new(x as i16, y as i16);
            if grid[p_w] == b'#' {
                last_west = Point::new(x as i16 + 1, y as i16);
            } else {
                jump_grid[p_w].data[3] = last_west;
            }

            let rx = w - 1 - x;
            let p_e = Point::new(rx as i16, y as i16);
            if grid[p_e] == b'#' {
                last_east = Point::new(rx as i16 - 1, y as i16);
            } else {
                jump_grid[p_e].data[1] = last_east;
            }
        }
    }

    for x in 0..w {
        let mut last_north = END;
        let mut last_south = END;
        for y in 0..h {
            let p_n = Point::new(x as i16, y as i16);
            if grid[p_n] == b'#' {
                last_north = Point::new(x as i16, y as i16 + 1);
            } else {
                jump_grid[p_n].data[0] = last_north;
            }

            let ry = h - 1 - y;
            let p_s = Point::new(x as i16, ry as i16);
            if grid[p_s] == b'#' {
                last_south = Point::new(x as i16, ry as i16 - 1);
            } else {
                jump_grid[p_s].data[2] = last_south;
            }
        }
    }

    jump_grid
}

fn read_and_parse(path: &str) -> (Grid<u8>, Point) {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut grid = Grid::map_from_str(&input, |c| c as u8);
    let start = grid.find(&b'^').unwrap();
    grid[start] = b'.';

    (grid, start)
}

fn step_with_jump(
    jump_grid: &Grid<Jump>,
    pos: Point,
    dir: Point,
    obstruct: Point,
) -> Option<(Point, Point)> {
    let mut jump = jump_grid[pos].get(dir_to_u8(dir));
    let next_dir = rotate_dir(dir);

    if dir.x == 0 && obstruct.x == pos.x {
        if dir.y < 0 && obstruct.y < pos.y && (jump == END || obstruct.y >= jump.y) {
            jump = Point::new(pos.x, obstruct.y + 1);
        }
        if dir.y > 0 && obstruct.y > pos.y && (jump == END || obstruct.y <= jump.y) {
            jump = Point::new(pos.x, obstruct.y - 1);
        }
    } else if dir.y == 0 && obstruct.y == pos.y {
        if dir.x < 0 && obstruct.x < pos.x && (jump == END || obstruct.x >= jump.x) {
            jump = Point::new(obstruct.x + 1, pos.y);
        }
        if dir.x > 0 && obstruct.x > pos.x && (jump == END || obstruct.x <= jump.x) {
            jump = Point::new(obstruct.x - 1, pos.y);
        }
    }

    if jump == END {
        None
    } else {
        Some((jump, next_dir))
    }
}

fn cycle(
    jump_grid: &Grid<Jump>,
    mut pos: Point,
    mut dir: Point,
    obstruct: Point,
    stamp: u16,
    seen: &mut Grid<(u8, u16)>,
) -> bool {
    loop {
        let dir_u8 = dir_to_u8(dir);
        let (seen_val, seen_stamp) = &mut seen[pos];
        match (*seen_stamp == stamp, *seen_val & dir_u8 != 0) {
            (true, true) => return true,
            (true, false) => {
                *seen_val |= dir_u8;
            }
            (false, _) => {
                *seen_val = dir_u8;
                *seen_stamp = stamp;
            }
        };

        if let Some((next_pos, next_dir)) = step_with_jump(jump_grid, pos, dir, obstruct) {
            pos = next_pos;
            dir = next_dir;
        } else {
            return false;
        }
    }
}

fn solve_both(grid: &Grid<u8>, start: Point) -> (usize, usize) {
    let jump_grid = get_jump_grid(grid);
    let mut seen = Grid::new(grid.width(), grid.height(), false);
    let mut obstruct = Grid::new(grid.width(), grid.height(), false);
    let mut cycle_seen = Grid::new(grid.width(), grid.height(), (0u8, 0u16));
    let mut stamp = 0u16;
    let mut count = 0usize;
    let mut current_pos = start;
    let mut current_dir = Point::unit_north();
    let mut next_pos = current_pos + current_dir;
    obstruct[start] = true;

    while let Some(val) = grid.get(next_pos) {
        seen[current_pos] = true;
        if *val == b'#' {
            current_dir = rotate_dir(current_dir);
            next_pos = current_pos + current_dir;
        } else {
            if !obstruct[next_pos] {
                if cycle(
                    &jump_grid,
                    current_pos,
                    rotate_dir(current_dir),
                    next_pos,
                    stamp,
                    &mut cycle_seen,
                ) {
                    count += 1;
                }
                obstruct[next_pos] = true;
                stamp += 1;
            }
            current_pos = next_pos;
            next_pos = current_pos + current_dir;
        }
    }
    seen[current_pos] = true;

    (seen.iter().filter(|&&v| v).count(), count)
}

pub fn solve() -> SolutionPair {
    let (grid, start) = read_and_parse("inputs/year2024/day06.txt");
    let (sol1, sol2) = solve_both(&grid, start);

    (Solution::from(sol1), Solution::from(sol2))
}
