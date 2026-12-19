use common::{Point2, Solution, SolutionPair};
use rustc_hash::FxHashMap;
use std::fs::read_to_string;

struct Equation {
    terms: [(usize, f64); 4],
    size: usize,
    rhs: Point2<f64>,
}

impl Equation {
    fn new() -> Self {
        Self {
            terms: [(0, 0.0); 4],
            size: 0,
            rhs: Point2::default(),
        }
    }
    fn add_term(&mut self, var: usize, coeff: f64) {
        self.terms[self.size] = (var, coeff);
        self.size += 1;
    }
    fn set_rhs(&mut self, rhs: Point2<f64>) {
        self.rhs = rhs;
    }
    fn scale(&mut self, factor: f64) {
        for i in 0..self.size {
            self.terms[i].1 *= factor;
        }
        self.rhs *= factor;
    }
    fn add_scaled(&mut self, other: &Self, factor: f64) {
        for (var, coeff) in &other.terms[..other.size] {
            let mut found = false;
            for i in 0..self.size {
                if self.terms[i].0 == *var {
                    self.terms[i].1 += coeff * factor;
                    if is_zero(self.terms[i].1) {
                        self.terms[i] = self.terms[self.size - 1];
                        self.size -= 1;
                    }
                    found = true;
                    break;
                }
            }
            if !found {
                self.add_term(*var, coeff * factor);
            }
        }
        self.rhs += other.rhs * factor;
    }
}

fn is_zero(value: f64) -> bool {
    value.abs() < 1e-9
}

fn get_index<'a>(name: &'a str, map: &mut FxHashMap<&'a str, usize>) -> usize {
    let next_index = map.len();
    *map.entry(name).or_insert(next_index)
}

fn read_and_parse(path: &str) -> (Vec<Equation>, usize, usize, usize) {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut vars: FxHashMap<&str, usize> = FxHashMap::default();
    let mut equations: Vec<Equation> = Vec::new();

    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").unwrap();
        let index = get_index(name, &mut vars);
        let mut equation = Equation::new();
        equation.add_term(index, 1.0);

        match rest {
            _ if rest.starts_with("at ") => {
                let (x, y) = rest[3..].split_once(",").unwrap();
                let point = Point2::new(x.parse().unwrap(), y.parse().unwrap());
                equation.set_rhs(point);
            }
            _ if rest.starts_with("between ") => {
                let (a, b) = rest[8..].split_once(" and ").unwrap();
                equation.add_term(get_index(a, &mut vars), -0.5);
                equation.add_term(get_index(b, &mut vars), -0.5);
            }
            _ => {
                let (delta, a) = rest.split_once(" from ").unwrap();
                let (dx, dy) = delta.split_once(",").unwrap();
                equation.add_term(get_index(a, &mut vars), -1.0);
                equation.set_rhs(Point2::new(dx.parse().unwrap(), dy.parse().unwrap()));
            }
        }

        equations.push(equation);
    }

    (equations, vars["SHOVEL"], vars["X"], vars.len())
}

fn solve_eq(
    mut equations: Vec<Equation>,
    target1: usize,
    target2: usize,
    num_vars: usize,
) -> (Point2<f64>, Point2<f64>) {
    let mut alive = vec![true; equations.len()];

    let mut var_to_eqs: Vec<Vec<usize>> = vec![Vec::new(); num_vars];
    let mut buckets: Vec<Vec<usize>> = Vec::new();

    for (eq_id, eq) in equations.iter().enumerate() {
        for &(var, _) in &eq.terms[..eq.size] {
            var_to_eqs[var].push(eq_id);
        }
        if eq.size > 0 {
            if eq.size >= buckets.len() {
                buckets.resize_with(eq.size + 1, Vec::new);
            }
            buckets[eq.size].push(eq_id);
        }
    }

    let mut deferred: Vec<(usize, usize)> = Vec::with_capacity(equations.len());

    loop {
        let mut pivot_id = None;
        for (k, bucket) in buckets.iter_mut().enumerate().skip(1) {
            while let Some(eq_id) = bucket.pop() {
                if alive[eq_id] && equations[eq_id].size == k {
                    pivot_id = Some(eq_id);
                    break;
                }
            }
            if pivot_id.is_some() {
                break;
            }
        }

        let Some(p_id) = pivot_id else {
            break;
        };

        alive[p_id] = false;

        let (var, coeff) = equations[p_id].terms[..equations[p_id].size]
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .copied()
            .unwrap();
        equations[p_id].scale(1.0 / coeff);

        let affected = std::mem::take(&mut var_to_eqs[var]);

        for eq_id in affected {
            if !alive[eq_id] {
                continue;
            }

            let Some(&c) = equations[eq_id].terms[..equations[eq_id].size]
                .iter()
                .find_map(|(v, coeff)| if *v == var { Some(coeff) } else { None })
            else {
                continue;
            };

            let old_size = equations[eq_id].size;
            let pivot_copy = Equation {
                terms: equations[p_id].terms,
                size: equations[p_id].size,
                rhs: equations[p_id].rhs,
            };

            equations[eq_id].add_scaled(&pivot_copy, -c);
            let new_size = equations[eq_id].size;

            if new_size == 0 {
                alive[eq_id] = false;
                continue;
            }

            for &(pv, _) in &pivot_copy.terms[..pivot_copy.size] {
                if pv != var {
                    var_to_eqs[pv].push(eq_id);
                }
            }

            if new_size != old_size {
                if new_size >= buckets.len() {
                    buckets.resize_with(new_size + 1, Vec::new);
                }
                buckets[new_size].push(eq_id);
            }
        }

        deferred.push((p_id, var));
    }

    let mut solved: Vec<Option<Point2<f64>>> = vec![None; num_vars];

    for (p_id, var) in deferred.into_iter().rev() {
        let pivot = &equations[p_id];
        let mut rhs = pivot.rhs;
        let mut solvable = true;

        for &(other_var, coeff) in &pivot.terms[..pivot.size] {
            if other_var == var {
                continue;
            }
            if let Some(val) = solved[other_var] {
                rhs -= val * coeff;
            } else {
                solvable = false;
                break;
            }
        }

        if solvable {
            solved[var] = Some(rhs);
        }
    }

    (solved[target1].unwrap(), solved[target2].unwrap())
}

fn part1(p: Point2<f64>) -> String {
    format!("{p:.0}")
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap()
        .to_owned()
}

fn part2(p: Point2<f64>) -> String {
    format!("{p:.0}")
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap()
        .to_owned()
}

pub fn solve() -> SolutionPair {
    let (equations, target1, target2, num_vars) = read_and_parse("inputs/year2026/day07.txt");
    let (t1, t2) = solve_eq(equations, target1, target2, num_vars);
    let sol1 = part1(t1);
    let sol2 = part2(t2);

    (Solution::from(sol1), Solution::from(sol2))
}
