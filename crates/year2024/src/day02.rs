use common::{Solution, SolutionPair, StrExt};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Vec<Vec<i8>> {
    read_to_string(path)
        .expect("Failed to read input file")
        .lines()
        .map(|line| line.iter_unsigned().map(|c| c as i8).collect())
        .collect()
}

fn diff(a: i8, b: i8) -> i8 {
    let diff = b - a;
    if diff.abs() < 1 || diff.abs() > 3 {
        0
    } else {
        diff.signum()
    }
}

fn part1(reports: &[Vec<i8>]) -> usize {
    reports
        .iter()
        .filter(|report| {
            let check = report.windows(2).map(|w| diff(w[0], w[1])).sum::<i8>();
            check.unsigned_abs() == report.len() as u8 - 1
        })
        .count()
}

fn part2(reports: &[Vec<i8>]) -> usize {
    reports
        .iter()
        .filter(|report| {
            let check = report
                .windows(2)
                .map(|window| diff(window[0], window[1]))
                .sum::<i8>();
            if check.unsigned_abs() == report.len() as u8 - 1 {
                return true;
            }

            (0..report.len()).any(|i| {
                let mut check = check;

                if i > 0 {
                    check -= diff(report[i - 1], report[i]);
                }
                if i < report.len() - 1 {
                    check -= diff(report[i], report[i + 1]);
                }
                if 0 < i && i < report.len() - 1 {
                    check += diff(report[i - 1], report[i + 1]);
                }

                check.unsigned_abs() == report.len() as u8 - 2
            })
        })
        .count()
}

pub fn solve() -> SolutionPair {
    let reports = read_and_parse("inputs/year2024/day02.txt");
    let sol1 = part1(&reports);
    let sol2 = part2(&reports);

    (Solution::from(sol1), Solution::from(sol2))
}
