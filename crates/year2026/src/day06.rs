use common::{Solution, SolutionPair};
use std::collections::VecDeque;
use std::fs::read_to_string;

const COORDINATES: [(i32, i32); 4] = [(0, 0), (47, 30), (29, 59), (56, 35)];

fn add_edge(map: &mut [[i32; 4]; 2027], node1: usize, node2: usize) {
    let pos1 = map[node1].iter().position(|&n| n == i32::MAX).unwrap();
    map[node1][pos1] = node2 as i32;

    let pos2 = map[node2].iter().position(|&n| n == i32::MAX).unwrap();
    map[node2][pos2] = node1 as i32;
}

fn read_and_parse(path: &str) -> [[i32; 4]; 2027] {
    let mut result = [[i32::MAX; 4]; 2027];
    read_to_string(path)
        .expect("Failed to read input file")
        .lines()
        .for_each(|line| {
            let (node, neighbors) = line.split_once('-').unwrap();
            let node: usize = node.parse().unwrap();
            neighbors
                .split(',')
                .map(|n| n.parse::<usize>().unwrap())
                .for_each(|neighbor| add_edge(&mut result, node, neighbor));
        });

    result
}

fn get_distances(map: &[[i32; 4]; 2027], start: usize) -> [u32; 2027] {
    let mut distances = [u32::MAX; 2027];
    let mut queue = VecDeque::with_capacity(2027);

    queue.push_back(start);
    distances[start] = 0;

    while let Some(current) = queue.pop_front() {
        let current_distance = distances[current];

        for &neighbor in map[current].iter() {
            if neighbor == i32::MAX {
                break;
            }
            let neighbor = neighbor as usize;
            if distances[neighbor] == u32::MAX {
                distances[neighbor] = current_distance + 1;
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn get_relative_coordinates(
    distances1: &[u32; 2027],
    distances2: &[u32; 2027],
    target: usize,
) -> (i32, i32) {
    let distance1 = distances1[target] as i32;
    let distance2 = distances2[target] as i32;
    let ry = (distance1 + distance2 - 40) / 2;
    let rx = distance1 - ry;

    (rx, ry)
}

fn transform((x, y): (i32, i32), symmetry: u32) -> (i32, i32) {
    match symmetry {
        0 => (x, y),
        1 => (40 - x, y),
        2 => (x, 40 - y),
        3 => (40 - x, 40 - y),
        4 => (y, x),
        5 => (40 - y, x),
        6 => (y, 40 - x),
        7 => (40 - y, 40 - x),
        _ => panic!("Invalid symmetry"),
    }
}

fn part1(distances1: &[u32; 2027], distances2: &[u32; 2027]) -> u32 {
    distances1
        .iter()
        .enumerate()
        .filter(|&(_, &d)| d == 40)
        .find(|&(node, _)| distances2[node] == 40)
        .map(|(node, _)| node as u32)
        .unwrap()
}

fn part2(distances1: &[u32; 2027], distances2: &[u32; 2027]) -> String {
    let relative_coord: [(i32, i32); 4] = [
        (0, 0),
        get_relative_coordinates(distances1, distances2, 1),
        get_relative_coordinates(distances1, distances2, 2),
        get_relative_coordinates(distances1, distances2, 3),
    ];
    let relative_target: (i32, i32) = get_relative_coordinates(distances1, distances2, 2026);

    'outer: for symmetry in 0..8 {
        let t1 = transform(relative_coord[1], symmetry);
        let dx = COORDINATES[1].0 - t1.0;
        let dy = COORDINATES[1].1 - t1.1;

        for i in 2..4 {
            let mut transformed = transform(relative_coord[i], symmetry);
            transformed.0 += dx;
            transformed.1 += dy;

            if transformed != COORDINATES[i] {
                continue 'outer;
            }
        }
        let transformed_target = transform(relative_target, symmetry);
        return format!(
            "{},{}",
            transformed_target.0 + dx,
            transformed_target.1 + dy
        );
    }

    unreachable!()
}

pub fn solve() -> SolutionPair {
    let map = read_and_parse("inputs/year2026/day06.txt");
    let first_corner = map
        .iter()
        .enumerate()
        .filter(|&(_, neighbors)| neighbors[0] != i32::MAX)
        .find(|&(_, neighbors)| neighbors[2] == i32::MAX)
        .map(|(node, _)| node)
        .unwrap();
    let distances1 = get_distances(&map, first_corner);
    let second_corner = map
        .iter()
        .enumerate()
        .filter(|&(_, neighbors)| neighbors[0] != i32::MAX)
        .find(|&(node, neighbors)| neighbors[2] == i32::MAX && distances1[node] == 40)
        .map(|(node, _)| node)
        .unwrap();
    let distances2 = get_distances(&map, second_corner);
    let sol1 = part1(&distances1, &distances2);
    let sol2 = part2(&distances1, &distances2);

    (Solution::from(sol1), Solution::from(sol2))
}
