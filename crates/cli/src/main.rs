use common::SolutionPair;
use std::env;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: cli <year> <day1> [<day2> ...]");
        std::process::exit(1);
    }

    let year: u16 = args[1].parse().expect("Invalid year");
    let days: Vec<u8> = args[2..]
        .iter()
        .map(|arg| arg.parse().expect("Invalid day"))
        .collect();

    let mut runtime = 0.0;

    for &day in &days {
        let Some(func) = get_solver(year, day) else {
            eprintln!("Year {year} day {day:02} is not implemented or enabled.");
            continue;
        };

        let start = Instant::now();
        let (part1, part2) = func();
        let duration = start.elapsed().as_nanos() as f64 / 1_000_000.0;

        println!("\n=== {year} Day {day:02} ===");
        println!("  . Part 1: {part1}");
        println!("  . Part 2: {part2}");
        println!("  . Time: {:.4} ms", duration);
        runtime += duration;
    }

    if days.len() > 1 {
        println!("\nTotal runtime: {:.4} ms", runtime);
    }
}

fn get_solver(year: u16, day: u8) -> Option<fn() -> SolutionPair> {
    match year {
        #[cfg(feature = "year2026")]
        2026 => year2026::get_day_solver(day),
        #[cfg(feature = "year2025")]
        2025 => year2025::get_day_solver(day),
        #[cfg(feature = "year2024")]
        2024 => year2024::get_day_solver(day),
        _ => None,
    }
}
