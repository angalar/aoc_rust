use common::{Solution, SolutionPair};
use rustc_hash::FxHashMap;
use std::fs::read_to_string;

struct Important {
    you: u16,
    out: u16,
    dac: u16,
    fft: u16,
    svr: u16,
}

fn get_index<'a>(name: &'a str, map: &mut FxHashMap<&'a str, u16>) -> u16 {
    let next_index = map.len() as u16;
    *map.entry(name).or_insert(next_index)
}

fn read_and_parse(path: &str) -> (FxHashMap<u16, Vec<u16>>, Important) {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut map: FxHashMap<&str, u16> = FxHashMap::default();
    let mut graph: FxHashMap<u16, Vec<u16>> = FxHashMap::default();

    for line in input.lines() {
        let (parent, rest) = line.split_once(": ").unwrap();
        let parent_index = get_index(parent, &mut map);
        let children: Vec<u16> = rest
            .split_whitespace()
            .map(|child| get_index(child, &mut map))
            .collect();
        graph.insert(parent_index, children);
    }

    let important = Important {
        you: map["you"],
        out: map["out"],
        dac: map["dac"],
        fft: map["fft"],
        svr: map["svr"],
    };

    (graph, important)
}

fn dfs(graph: &FxHashMap<u16, Vec<u16>>, start: u16, end: u16) -> usize {
    let mut stack = Vec::new();
    let mut current = start;
    let mut next_child = 0;
    let mut current_count = 0;
    let mut memo = FxHashMap::default();
    memo.insert(end, 1);

    loop {
        if let Some(children) = graph.get(&current)
            && next_child < children.len()
        {
            if let Some(count) = memo.get(&children[next_child]) {
                current_count += *count;
                next_child += 1;
            } else {
                stack.push((current, next_child, current_count));
                current = children[next_child];
                next_child = 0;
                current_count = 0;
            }
            continue;
        }
        memo.insert(current, current_count);

        if let Some((parent, child_idx, parent_count)) = stack.pop() {
            current = parent;
            next_child = child_idx + 1;
            current_count += parent_count;
        } else {
            return memo[&start];
        }
    }
}

fn part1(graph: &FxHashMap<u16, Vec<u16>>, important: &Important) -> usize {
    dfs(graph, important.you, important.out)
}

fn part2(graph: &FxHashMap<u16, Vec<u16>>, important: &Important) -> usize {
    let dac_to_fft = dfs(graph, important.dac, important.fft);
    if dac_to_fft != 0 {
        let svr_to_dac = dfs(graph, important.svr, important.dac);
        let fft_to_out = dfs(graph, important.fft, important.out);
        svr_to_dac * dac_to_fft * fft_to_out
    } else {
        let fft_to_dac = dfs(graph, important.fft, important.dac);
        let svr_to_fft = dfs(graph, important.svr, important.fft);
        let dac_to_out = dfs(graph, important.dac, important.out);
        svr_to_fft * fft_to_dac * dac_to_out
    }
}

pub fn solve() -> SolutionPair {
    let (graph, important) = read_and_parse("inputs/year2025/day11.txt");
    let sol1 = part1(&graph, &important);
    let sol2 = part2(&graph, &important);

    (Solution::from(sol1), Solution::from(sol2))
}
