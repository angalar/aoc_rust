use common::{Grid, Point, Solution, SolutionPair};
use std::fs::read_to_string;

const DIR: [u8; 4] = [0b1000, 0b0100, 0b0010, 0b0001];

fn from_char(c: char) -> u8 {
    match c {
        '#' => 0b0000,
        '.' => 0b1111,
        '|' => 0b1100,
        '-' => 0b0011,
        'F' => 0b0110,
        '7' => 0b0101,
        'L' => 0b1010,
        'J' => 0b1001,
        _ => panic!("Invalid character: {}", c),
    }
}
fn get_coeff(tile: u8) -> u64 {
    match tile {
        0b1100 => 2,
        0b0011 => 3,
        0b0110 => 5,
        0b0101 => 7,
        0b1010 => 11,
        0b1001 => 13,
        _ => 0,
    }
}
fn get_time(tile: u8, pos: Point) -> u64 {
    get_coeff(tile) * (pos.y as u64 + 1000 * pos.x as u64 + 1)
}
fn get_neighbor(pos: Point, dir: u8) -> Point {
    match dir {
        0b1000 => pos.north(),
        0b0100 => pos.south(),
        0b0010 => pos.east(),
        0b0001 => pos.west(),
        _ => panic!("Invalid direction: {}", dir),
    }
}
fn connect_components(
    components: &mut Grid<Point>,
    u: Point,
    v: Point,
    stack: Option<&mut Vec<(Point, Point)>>,
) {
    let end_u = components[u];
    let end_v = components[v];

    components[end_u] = end_v;
    components[end_v] = end_u;

    if let Some(stack) = stack
        && end_u.manhattan_distance(end_v) == 1
    {
        stack.push((end_u, end_v));
    }
}
fn opposite(dir: u8) -> u8 {
    ((dir & 0b1010) >> 1) | ((dir & 0b0101) << 1)
}
fn add_must_bit(board: &mut Grid<u8>, pos: Point, dir: u8) {
    let tile = &mut board[pos];
    if tile.count_ones() > 2 {
        *tile |= dir << 4;
        if (*tile >> 4).count_ones() == 2 {
            *tile >>= 4;
        }
    }
}
fn read_and_parse(path: &str) -> (Grid<u8>, Grid<Point>) {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut board = Grid::map_from_str(&input, from_char);
    let width = board.width();
    let height = board.height();
    for y in 0..height {
        board[(0, y)] &= 0b1110;
        board[(width - 1, y)] &= 0b1101;
    }
    for x in 0..width {
        board[(x, 0)] &= 0b0111;
        board[(x, height - 1)] &= 0b1011;
    }

    let mut components = Grid::new(width, height, Point::default());
    for pos in components.points() {
        components[pos] = pos;
    }

    for pos in board.points() {
        let tile = board[pos];
        if tile.count_ones() == 2 {
            let low_dir = tile.isolate_lowest_one();
            let high_dir = tile ^ low_dir;
            for dir in [low_dir, high_dir] {
                let n = get_neighbor(pos, dir);
                let opp = opposite(dir);

                if board[n].count_ones() > 2 {
                    add_must_bit(&mut board, n, opp);
                    connect_components(&mut components, pos, n, None);
                } else if dir == 0b0010 || dir == 0b0100 {
                    connect_components(&mut components, pos, n, None);
                }
            }
        }
    }

    (board, components)
}
fn connect(
    board: &Grid<u8>,
    components: &mut Grid<Point>,
    pos: Point,
    mask: u8,
    stack: &mut Vec<Point>,
    mut open_stack: Option<&mut Vec<(Point, Point)>>,
) {
    let low_dir = mask.isolate_lowest_one();
    let high_dir = mask ^ low_dir;

    for dir in [low_dir, high_dir] {
        let n = get_neighbor(pos, dir);
        if board[n].count_ones() > 2 {
            connect_components(components, pos, n, open_stack.as_deref_mut());
        }
    }

    stack.push(pos);
}
fn propagate(
    board: &mut Grid<u8>,
    components: &mut Grid<Point>,
    stack: &mut Vec<Point>,
    mut open_stack: Option<&mut Vec<(Point, Point)>>,
) {
    while let Some(pos) = stack.pop() {
        let tile = board[pos];

        for (i, &neighbor) in pos.neighbors4().iter().enumerate() {
            let opp = DIR[i ^ 1];
            let tile_val = tile & DIR[i];
            let mut neighbor_just_resolved: Option<u8> = None;
            if let Some(neighbor_tile) = board.get_mut(neighbor)
                && neighbor_tile.count_ones() > 2
            {
                if tile_val == 0 && (*neighbor_tile & opp) != 0 {
                    *neighbor_tile &= !opp;
                    let mask = *neighbor_tile & 0b1111;
                    if mask.count_ones() == 2 {
                        *neighbor_tile = mask;
                        neighbor_just_resolved = Some(mask);
                    }
                } else if tile_val != 0 && ((*neighbor_tile >> 4) & opp) == 0 {
                    *neighbor_tile |= opp << 4;
                    if (*neighbor_tile >> 4).count_ones() == 2 {
                        *neighbor_tile >>= 4;
                        stack.push(neighbor);
                    }
                }
            }

            if let Some(mask) = neighbor_just_resolved {
                connect(
                    board,
                    components,
                    neighbor,
                    mask,
                    stack,
                    open_stack.as_deref_mut(),
                );
            }
        }
    }
}
fn remove_edge(
    board: &mut Grid<u8>,
    components: &mut Grid<Point>,
    pos: Point,
    dir: u8,
    stack: &mut Vec<Point>,
    open_stack: &mut Vec<(Point, Point)>,
) {
    if (board[pos] & dir) == 0 {
        return;
    }
    board[pos] &= !dir;
    let mask = board[pos] & 0b1111;
    if mask.count_ones() == 2 {
        connect(board, components, pos, mask, stack, Some(open_stack));
        board[pos] = mask;
    }
}
fn get_result(board: &Grid<u8>) -> u64 {
    board
        .enumerate()
        .map(|(pos, &tile)| get_time(tile, pos))
        .sum()
}

fn part1(board: &mut Grid<u8>, components: &mut Grid<Point>) -> u64 {
    let mut stack: Vec<Point> = board
        .enumerate()
        .filter(|&(_, &tile)| tile.count_ones() <= 2)
        .map(|(pos, _)| pos)
        .collect();

    propagate(board, components, &mut stack, None);

    get_result(board)
}

fn part2(board: &mut Grid<u8>, components: &mut Grid<Point>) -> u64 {
    let mut stack: Vec<Point> = Vec::new();
    let mut open_stack: Vec<(Point, Point)> = Vec::new();
    for (pos, &tile) in board.enumerate() {
        if (tile >> 4).count_ones() == 1 {
            let end = components[pos];
            if pos.manhattan_distance(end) == 1 {
                open_stack.push((pos, end));
            }
        }
    }

    while let Some((u, v)) = open_stack.pop() {
        if components[u] == v
            && components[v] == u
            && board[u].count_ones() > 2
            && board[v].count_ones() > 2
        {
            let dir_v = match (u.x - v.x, u.y - v.y) {
                (1, 0) => 0b0010,
                (-1, 0) => 0b0001,
                (0, 1) => 0b0100,
                (0, -1) => 0b1000,
                _ => panic!("Invalid neighbor: {:?} and {:?}", u, v),
            };
            let dir_u = opposite(dir_v);
            for (pos, dir) in [(u, dir_u), (v, dir_v)] {
                remove_edge(board, components, pos, dir, &mut stack, &mut open_stack);
                propagate(board, components, &mut stack, Some(&mut open_stack));
            }
        }
    }

    get_result(board)
}

pub fn solve() -> SolutionPair {
    let (mut board, mut components) = read_and_parse("inputs/year2026/day09.txt");
    let sol1 = part1(&mut board, &mut components);
    let sol2 = part2(&mut board, &mut components);

    (Solution::from(sol1), Solution::from(sol2))
}
