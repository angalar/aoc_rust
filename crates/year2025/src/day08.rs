use common::{Point3, Solution, SolutionPair, StrExt};
use itertools::Itertools;
use std::fs::read_to_string;
use std::mem::swap;

const PAIR_COUNT: usize = 1000;

type Point = Point3<u64>;

fn read_and_parse(path: &str) -> Vec<Point> {
    read_to_string(path)
        .expect("Failed to read input file")
        .iter_unsigned()
        .tuples()
        .map(|(x, y, z)| Point::new(x, y, z))
        .collect()
}

fn distance(a: Point, b: Point) -> u64 {
    let dx = a.x.abs_diff(b.x);
    let dy = a.y.abs_diff(b.y);
    let dz = a.z.abs_diff(b.z);
    dx * dx + dy * dy + dz * dz
}

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }
    fn find(&mut self, mut a: usize) -> usize {
        while self.parent[a] != a {
            self.parent[a] = self.parent[self.parent[a]];
            a = self.parent[a];
        }
        a
    }
    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut a = self.find(a);
        let mut b = self.find(b);
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.size[b] = 0;
        self.components -= 1;
        true
    }
}

#[derive(Debug, Clone, Copy)]
struct Edge {
    dist: u64,
    a: u16,
    b: u16,
}

impl Edge {
    fn new(a: usize, b: usize, dist: u64) -> Self {
        Self {
            dist,
            a: a as u16,
            b: b as u16,
        }
    }
}

fn solve_both(boxes: &[Point]) -> (usize, u64) {
    let n = boxes.len();
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);

    for (i, &box_a) in boxes.iter().enumerate().take(n - 1) {
        for (j, &box_b) in boxes.iter().enumerate().skip(i + 1) {
            edges.push(Edge::new(i, j, distance(box_a, box_b)));
        }
    }

    edges.select_nth_unstable_by_key(PAIR_COUNT, |e| e.dist);
    edges[..PAIR_COUNT].sort_unstable_by_key(|e| e.dist);

    let mut dsu = Dsu::new(n);
    for edge in &edges[..PAIR_COUNT] {
        dsu.union(edge.a as usize, edge.b as usize);
    }

    let mut top3 = [0usize; 3];
    for &s in dsu.size.iter().take(n).filter(|&&s| s > 0) {
        if s > top3[0] {
            top3 = [s, top3[0], top3[1]];
        } else if s > top3[1] {
            top3 = [top3[0], s, top3[1]];
        } else if s > top3[2] {
            top3[2] = s;
        }
    }
    let sol1 = top3[0] * top3[1] * top3[2];

    let mut skip = PAIR_COUNT;
    let chunk = 4 * PAIR_COUNT;
    let mut sol2 = 0;

    'outer: while skip < edges.len() {
        let next_skip = (skip + chunk).min(edges.len());
        if next_skip < edges.len() {
            edges[skip..].select_nth_unstable_by_key(chunk, |e| e.dist);
        }
        edges[skip..next_skip].sort_unstable_by_key(|e| e.dist);

        for edge in &edges[skip..next_skip] {
            let a = edge.a as usize;
            let b = edge.b as usize;
            if dsu.union(a, b) && dsu.components == 1 {
                sol2 = boxes[a].x * boxes[b].x;
                break 'outer;
            }
        }
        skip = next_skip;
    }

    (sol1, sol2)
}

pub fn solve() -> SolutionPair {
    let boxes = read_and_parse("inputs/year2025/day08.txt");
    let (sol1, sol2) = solve_both(&boxes);

    (Solution::from(sol1), Solution::from(sol2))
}
