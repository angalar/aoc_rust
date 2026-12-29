use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

const DIRS: [Point; 4] = [
    Point { x: 0, y: -1 },
    Point { x: 1, y: 0 },
    Point { x: 0, y: 1 },
    Point { x: -1, y: 0 },
];

fn byte_to_dir(b: u8) -> u8 {
    match b {
        b'^' => 0,
        b'>' => 1,
        b'v' => 2,
        b'<' => 3,
        _ => panic!("Invalid direction character: {}", b as char),
    }
}

fn read_and_parse(path: &str) -> (Grid<u8>, Vec<u8>) {
    let input = read_to_string(path).expect("Failed to read input file");
    let (warehouse, moves) = input.split_once("\n\n").unwrap();
    let warehouse = Grid::map_from_str(warehouse, |c| c as u8);
    let moves = moves
        .bytes()
        .filter(|&b| b != b'\n')
        .map(byte_to_dir)
        .collect();

    (warehouse, moves)
}
fn wide_warehouse(warehouse: &Grid<u8>) -> Grid<u8> {
    let mut wide = Grid::new(warehouse.width() * 2, warehouse.height(), 0);
    for (pos, &v) in warehouse.enumerate() {
        let left = Point::new(pos.x * 2, pos.y);
        let right = left.east();
        let (new_v, new_v2) = match v {
            b'#' => (b'#', b'#'),
            b'.' | b'@' => (b'.', b'.'),
            b'O' => (b'[', b']'),
            _ => panic!("Invalid warehouse character: {}", v as char),
        };
        wide[left] = new_v;
        wide[right] = new_v2;
    }

    wide
}

fn step(warehouse: &mut Grid<u8>, pos: Point, dir: Point) -> bool {
    let next_pos = pos + dir;
    match warehouse[next_pos] {
        b'#' => false,
        b'.' => {
            warehouse[next_pos] = b'O';
            true
        }
        b'O' => step(warehouse, next_pos, dir),
        _ => panic!(
            "Invalid warehouse character {}",
            warehouse[next_pos] as char
        ),
    }
}

fn can_move(warehouse: &Grid<u8>, pos: Point, dir: Point) -> bool {
    let val = warehouse[pos];
    let next_pos = pos + dir;
    match val {
        b'#' => false,
        b'.' => true,
        b'[' => {
            if dir == DIRS[1] {
                can_move(warehouse, next_pos.east(), dir)
            } else {
                can_move(warehouse, next_pos.east(), dir) && can_move(warehouse, next_pos, dir)
            }
        }
        b']' => {
            if dir == DIRS[3] {
                can_move(warehouse, next_pos.west(), dir)
            } else {
                can_move(warehouse, next_pos.west(), dir) && can_move(warehouse, next_pos, dir)
            }
        }
        _ => true,
    }
}

fn wide_step(warehouse: &mut Grid<u8>, pos: Point, dir: Point) {
    let next_pos = pos + dir;
    let val = warehouse[pos];
    match val {
        b'[' => {
            if dir == DIRS[1] {
                wide_step(warehouse, next_pos.east(), dir);
                warehouse[next_pos.east()] = b']';
                warehouse[next_pos] = b'[';
                warehouse[pos] = b'.';
            } else if dir == DIRS[3] {
                wide_step(warehouse, next_pos, dir);
                warehouse[next_pos] = b'[';
                warehouse[pos] = b']';
                warehouse[pos.east()] = b'.';
            } else {
                wide_step(warehouse, next_pos, dir);
                wide_step(warehouse, next_pos.east(), dir);
                warehouse[next_pos.east()] = b']';
                warehouse[next_pos] = b'[';
                warehouse[pos] = b'.';
                warehouse[pos.east()] = b'.';
            }
        }
        b']' => wide_step(warehouse, pos.west(), dir),
        _ => {}
    }
}

fn part1(mut warehouse: Grid<u8>, moves: &[u8], mut pos: Point) -> u64 {
    warehouse[pos] = b'.';
    for &dir in moves {
        let dir = DIRS[dir as usize];
        let next_pos = pos + dir;
        let next_v = warehouse[next_pos];
        match next_v {
            b'.' => pos = next_pos,
            b'O' if step(&mut warehouse, pos, dir) => {
                pos = next_pos;
                warehouse[pos] = b'.';
            }
            _ => {}
        }
    }

    warehouse
        .enumerate()
        .filter(|&(_, &v)| v == b'O')
        .map(|(pos, _)| pos.x as u64 + pos.y as u64 * 100)
        .sum()
}

fn part2(mut warehouse: Grid<u8>, moves: &[u8], mut pos: Point) -> u64 {
    pos = Point::new(pos.x * 2, pos.y);
    for &dir in moves {
        let dir = DIRS[dir as usize];
        let next_pos = pos + dir;
        if can_move(&warehouse, next_pos, dir) {
            wide_step(&mut warehouse, next_pos, dir);
            pos = next_pos;
        }
    }

    warehouse
        .enumerate()
        .filter(|&(_, &v)| v == b'[')
        .map(|(pos, _)| pos.x as u64 + pos.y as u64 * 100)
        .sum()
}

pub fn solve() -> SolutionPair {
    let (warehouse, moves) = read_and_parse("inputs/year2024/day15.txt");
    let wide = wide_warehouse(&warehouse);
    let start = warehouse.find(&b'@').unwrap();
    let sol1 = part1(warehouse, &moves, start);
    let sol2 = part2(wide, &moves, start);

    (Solution::from(sol1), Solution::from(sol2))
}
