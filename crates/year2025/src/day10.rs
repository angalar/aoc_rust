use common::{Solution, SolutionPair, StrExt, UnsignedIter, gcd, lcm};
use std::fs::read_to_string;
use std::str::FromStr;

struct Button {
    indexes: [usize; 10],
    size: usize,
    binary: u16,
}

impl Button {
    fn new(iter: UnsignedIter) -> Self {
        let mut indexes = [0; 10];
        let mut size = 0;
        let mut binary = 0u16;
        for index in iter {
            indexes[size] = index as usize;
            size += 1;
            binary |= 1 << index;
        }

        Self {
            indexes,
            size,
            binary,
        }
    }
    fn apply(&self, input: &[u16; 10]) -> [u16; 10] {
        let mut output = *input;
        for &i in &self.indexes[..self.size] {
            output[i] += 1;
        }

        output
    }
    fn get_binary(&self) -> u16 {
        self.binary
    }
}

struct Machine {
    controls: u16,
    buttons: Vec<Button>,
    energy: [u16; 10],
    size: usize,
}

impl FromStr for Machine {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (controls, rest) = s.split_once(']').ok_or(())?;
        let controls = controls
            .trim_start_matches('[')
            .bytes()
            .enumerate()
            .filter(|&(_, b)| b == b'#')
            .fold(0u16, |acc, b| acc | (1 << b.0));
        let (buttons, energy) = rest.split_once('{').ok_or(())?;
        let buttons = buttons
            .blocks_unsigned(b'(', b')')
            .map(Button::new)
            .collect();
        let (energy, size) = energy.trim_end_matches('}').iter_unsigned().fold(
            ([0u16; 10], 0),
            |(mut acc, i), n| {
                acc[i] = n as u16;
                (acc, i + 1)
            },
        );

        Ok(Self {
            controls,
            buttons,
            energy,
            size,
        })
    }
}

impl Machine {
    fn solve_controls(&self) -> u64 {
        let n = self.buttons.len();
        for k in 1..=n {
            let mut mask = (1u32 << k) - 1;
            let limit = 1u32 << n;

            while mask < limit {
                let mut m = mask;
                let mut state = 0u16;
                while m != 0 {
                    let i = m.trailing_zeros() as usize;
                    state ^= self.buttons[i].get_binary();
                    m &= m - 1;
                }
                if state == self.controls {
                    return k as u64;
                }

                let c = mask.isolate_lowest_one();
                let r = mask + c;
                mask = (((r ^ mask) >> 2) / c) | r;
            }
        }

        unreachable!()
    }
    fn get_matrix(&self) -> Vec<Vec<i64>> {
        let mut matrix = vec![vec![0i64; self.buttons.len() + 1]; self.size];
        for (j, button) in self.buttons.iter().enumerate() {
            for &i in &button.indexes[..button.size] {
                matrix[i][j] = 1;
            }
        }
        for i in 0..self.size {
            matrix[i][self.buttons.len()] = self.energy[i] as i64;
        }

        matrix
    }
    fn solve_energy(&self) -> u64 {
        let mut matrix = self.get_matrix();
        let pivot_cols = eliminate(&mut matrix);
        let cols = matrix[0].len();
        let num_buttons = self.buttons.len();

        let mut is_pivot = vec![false; num_buttons];
        for &p in &pivot_cols {
            is_pivot[p] = true;
        }
        let free_cols: Vec<usize> = (0..num_buttons).filter(|&c| !is_pivot[c]).collect();

        let free_max: Vec<i64> = free_cols
            .iter()
            .map(|&c| {
                let btn = &self.buttons[c];
                btn.indexes[..btn.size]
                    .iter()
                    .map(|&i| self.energy[i] as i64)
                    .min()
                    .unwrap_or(0)
            })
            .collect();

        if free_cols.is_empty() {
            return pivot_cols
                .iter()
                .enumerate()
                .map(|(r, &p)| matrix[r][cols - 1] / matrix[r][p])
                .sum::<i64>() as u64;
        }

        let ctx = SearchCtx {
            matrix: &matrix,
            pivot_cols: &pivot_cols,
            free_cols: &free_cols,
            free_max: &free_max,
        };

        let mut free_vals = vec![0i64; free_cols.len()];
        let mut best = i64::MAX;

        ctx.search(0, 0, &mut free_vals, &mut best);

        best as u64
    }
}

fn simplify_row(row: &mut [i64]) {
    let mut gcd_val = row
        .iter()
        .copied()
        .filter(|&x| x != 0)
        .map(i64::abs)
        .reduce(gcd)
        .unwrap_or(1);
    for &x in row.iter() {
        if x < 0 {
            gcd_val = -gcd_val;
            break;
        } else if x > 0 {
            break;
        }
    }
    if gcd_val.abs() > 1 || gcd_val < 0 {
        row.iter_mut().for_each(|x| *x /= gcd_val);
    }
}

fn eliminate(matrix: &mut [Vec<i64>]) -> Vec<usize> {
    let rows = matrix.len();
    let cols = matrix[0].len();
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    for col in 0..cols - 1 {
        if pivot_row >= rows {
            break;
        }

        let Some(r) = (pivot_row..rows).find(|&r| matrix[r][col] != 0) else {
            continue;
        };

        matrix.swap(pivot_row, r);
        let pivot_val = matrix[pivot_row][col];

        for r in 0..rows {
            if r == pivot_row {
                continue;
            }
            let a = matrix[r][col];
            if a == 0 {
                continue;
            }

            let lcm_val = lcm(pivot_val, a);
            let p_mult = lcm_val / pivot_val;
            let r_mult = lcm_val / a;
            for c in 0..cols {
                matrix[r][c] = matrix[r][c] * r_mult - matrix[pivot_row][c] * p_mult;
            }
            simplify_row(&mut matrix[r]);
        }

        pivot_cols.push(col);
        pivot_row += 1;
    }

    pivot_cols
}

struct SearchCtx<'a> {
    matrix: &'a [Vec<i64>],
    pivot_cols: &'a [usize],
    free_cols: &'a [usize],
    free_max: &'a [i64],
}

impl SearchCtx<'_> {
    fn search(&self, idx: usize, free_sum: i64, free_vals: &mut [i64], best: &mut i64) {
        if free_sum >= *best {
            return;
        }

        let last_idx = self.free_cols.len() - 1;
        if idx == last_idx {
            let rhs_col = self.matrix[0].len() - 1;
            let f_last = self.free_cols[last_idx];

            let mut lo = 0i64;
            let mut hi = self.free_max[last_idx].min(*best - free_sum - 1);

            for r in self.matrix.iter().take(self.pivot_cols.len()) {
                let rem = r[rhs_col]
                    - self
                        .free_cols
                        .iter()
                        .zip(free_vals.iter())
                        .take(last_idx)
                        .map(|(&f_col, &f_val)| r[f_col] * f_val)
                        .sum::<i64>();
                let coeff = r[f_last];

                if coeff > 0 {
                    hi = hi.min(rem.div_euclid(coeff));
                } else if coeff < 0 {
                    let a = -coeff;
                    lo = lo.max((-rem).div_euclid(a) + i64::from((-rem).rem_euclid(a) != 0));
                } else if rem < 0 {
                    return;
                }

                if lo > hi {
                    return;
                }
            }

            for val in lo..=hi {
                free_vals[last_idx] = val;
                let mut total = free_sum + val;
                if total >= *best {
                    break;
                }

                let mut valid = true;
                for (r, &p) in self.pivot_cols.iter().enumerate() {
                    let mut num = self.matrix[r][rhs_col];
                    for (fi, &f_col) in self.free_cols.iter().enumerate() {
                        num -= self.matrix[r][f_col] * free_vals[fi];
                    }
                    let denom = self.matrix[r][p];
                    if num < 0 || num % denom != 0 {
                        valid = false;
                        break;
                    }
                    total += num / denom;
                    if total >= *best {
                        valid = false;
                        break;
                    }
                }

                if valid {
                    *best = total;
                }
            }
            return;
        }

        let max_val = self.free_max[idx].min(*best - free_sum - 1);
        for val in 0..=max_val {
            free_vals[idx] = val;
            self.search(idx + 1, free_sum + val, free_vals, best);
        }
    }
}

fn read_and_parse(path: &str) -> Vec<Machine> {
    read_to_string(path)
        .expect("Failed to read input file")
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn part1(machines: &[Machine]) -> u64 {
    machines.iter().map(|m| m.solve_controls()).sum()
}

fn part2(machines: &[Machine]) -> u64 {
    machines.iter().map(|m| m.solve_energy()).sum()
}

pub fn solve() -> SolutionPair {
    let machines = read_and_parse("inputs/year2025/day10.txt");
    let sol1 = part1(&machines);
    let sol2 = part2(&machines);

    (Solution::from(sol1), Solution::from(sol2))
}
