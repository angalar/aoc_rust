use common::{Grid, Point, Solution, SolutionPair};
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::fs::read_to_string;
use std::str::FromStr;

const DOORS: [Point; 4] = [
    Point::new(0, 9),
    Point::new(9, 0),
    Point::new(18, 9),
    Point::new(9, 18),
];

#[derive(Debug, Clone)]
struct Room {
    id: u8,
    recursive: Grid<u8>,
    mundane: Grid<bool>,
}

impl FromStr for Room {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split("\n\n").collect();
        let id = parts[0]
            .strip_prefix("Room \"")
            .and_then(|s| s.strip_suffix("\":"))
            .unwrap()
            .bytes()
            .next()
            .unwrap();
        let recursive = Grid::map_from_str(parts[1], |c| u8::try_from(c).unwrap());
        let mundane = Grid::map_from_str(parts[2], |c| c == '#');

        Ok(Room {
            id,
            recursive,
            mundane,
        })
    }
}

impl Room {
    fn get_path_len(&self, start: Point, end: Point) -> Option<usize> {
        let mut queue = VecDeque::new();
        let mut visited = Grid::from_data(
            self.mundane.width(),
            self.mundane.height(),
            vec![usize::MAX; self.mundane.width() * self.mundane.height()],
        );

        queue.push_back(start);
        visited[start] = 1;

        while let Some(current) = queue.pop_front() {
            let current_len = visited[current];
            if current == end {
                return Some(current_len);
            }

            for neighbor in current
                .neighbors4_in_bounds(self.mundane.width() as i16, self.mundane.height() as i16)
            {
                if visited[neighbor] == usize::MAX && !self.mundane[neighbor] {
                    visited[neighbor] = current_len + 1;
                    queue.push_back(neighbor);
                }
            }
        }

        None
    }
    fn get_paths_len(&self) -> [usize; 6] {
        let mut paths = [usize::MAX; 6];
        for (i, &door1) in DOORS.iter().enumerate() {
            for (j, &door2) in DOORS.iter().enumerate().skip(i + 1) {
                if let Some(len) = self.get_path_len(door1, door2) {
                    paths[get_pair_index(i, j)] = len;
                }
            }
        }

        paths
    }
    fn get_path_value(
        &self,
        start: usize,
        end: usize,
        values: &FxHashMap<u8, [usize; 6]>,
    ) -> Option<usize> {
        const DIRS: [(i16, i16); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

        let start_pos = DOORS[start];
        let end_pos = DOORS[end];

        let mut queue = BinaryHeap::new();
        let mut visited = Grid::from_data(
            self.recursive.width(),
            self.recursive.height(),
            vec![[usize::MAX; 4]; self.recursive.width() * self.recursive.height()],
        );

        visited[start_pos][start] = 0;
        queue.push((Reverse(0), start_pos, start));

        while let Some((Reverse(current_value), current, in_side)) = queue.pop() {
            if current_value > visited[current][in_side] {
                continue;
            }

            let room_id = self.recursive[current];
            let room_values = &values[&room_id];

            if current == end_pos {
                if in_side == end {
                    continue;
                }
                let exit_cost = room_values[get_pair_index(in_side, end)];
                if exit_cost != usize::MAX {
                    return Some(current_value + exit_cost);
                }
                continue;
            }

            for out_side in 0..4 {
                if out_side == in_side {
                    continue;
                }

                let step_cost = room_values[get_pair_index(in_side, out_side)];
                if step_cost == usize::MAX {
                    continue;
                }

                let (dx, dy) = DIRS[out_side];
                let nx = current.x + dx;
                let ny = current.y + dy;

                let next = Point::new(nx, ny);
                if self.recursive.is_in_bounds(next) {
                    let next_in_side = out_side ^ 2;
                    let next_value = current_value + step_cost;

                    if next_value < visited[next][next_in_side] {
                        visited[next][next_in_side] = next_value;
                        queue.push((Reverse(next_value), next, next_in_side));
                    }
                }
            }
        }

        None
    }
    fn get_paths_value(&self, values: &FxHashMap<u8, [usize; 6]>) -> [usize; 6] {
        let mut paths = [usize::MAX; 6];
        for i in 0..4 {
            for j in (i + 1)..4 {
                if let Some(len) = self.get_path_value(i, j, values) {
                    paths[get_pair_index(i, j)] = len;
                }
            }
        }

        paths
    }
}

fn get_pair_index(i: usize, j: usize) -> usize {
    if i > j {
        return get_pair_index(j, i);
    }
    match (i, j) {
        (0, 1) => 0,
        (0, 2) => 1,
        (0, 3) => 2,
        (1, 2) => 3,
        (1, 3) => 4,
        (2, 3) => 5,
        _ => panic!("Invalid pair of indices: ({}, {})", i, j),
    }
}

fn get_mundane_values(rooms: &FxHashMap<u8, Room>) -> FxHashMap<u8, [usize; 6]> {
    rooms
        .iter()
        .map(|(&id, room)| (id, room.get_paths_len()))
        .collect()
}

fn read_and_parse(path: &str) -> FxHashMap<u8, Room> {
    read_to_string(path)
        .expect("Failed to read input file")
        .split("\n\n\n")
        .map(|s| s.parse::<Room>().unwrap())
        .map(|room| (room.id, room))
        .collect()
}

fn part1(rooms: &FxHashMap<u8, Room>) -> usize {
    let mundane_values = get_mundane_values(rooms);
    let mut values: FxHashMap<u8, [usize; 6]> = rooms
        .iter()
        .map(|(&id, room)| (id, room.get_paths_value(&mundane_values)))
        .collect();

    for _ in 0..8 {
        let new_values: FxHashMap<u8, [usize; 6]> = rooms
            .iter()
            .map(|(&id, room)| (id, room.get_paths_value(&values)))
            .collect();
        values = new_values;
    }

    let result = values[&b'T'][get_pair_index(0, 2)];

    result - 1
}
fn part2(_data: &str) -> u64 {
    0
}

pub fn solve() -> SolutionPair {
    let rooms = read_and_parse("inputs/year2026/day12.txt");
    let sol1 = part1(&rooms);
    let sol2 = part2("");

    (Solution::from(sol1), Solution::from(sol2))
}
