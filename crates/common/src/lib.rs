pub mod bucket_queue;
pub mod grid;
pub mod interval;
pub mod point;
pub mod solution;
pub mod utils;

pub use bucket_queue::BucketQueue;
pub use grid::Grid;
pub use interval::Interval;
pub use point::{Point, Point2, Point3, Point3D, Point3DF, PointF};
pub use solution::Solution;
pub use utils::{SignedIter, StrExt, UnsignedIter, extended_gcd, gcd, lcm, mod_inverse};
pub type SolutionPair = (Solution, Solution);

#[macro_export]
macro_rules! register_days {
    ($($num:expr => $mod:ident),* $(,)?) => {
        $(mod $mod;)*

            pub fn get_day_solver(day: u8) -> Option<fn() -> $crate::SolutionPair> {
                match day {
                    $($num => Some($mod::solve),)*
                    _ => None,
                }
            }
    };

    (12) => {
        $crate::register_days!(
            1 => day01,
            2 => day02,
            3 => day03,
            4 => day04,
            5 => day05,
            6 => day06,
            7 => day07,
            8 => day08,
            9 => day09,
            10 => day10,
            11 => day11,
            12 => day12,
        );
    };

    (25) => {
        $crate::register_days!(
            1 => day01,
            2 => day02,
            3 => day03,
            4 => day04,
            5 => day05,
            6 => day06,
            7 => day07,
            8 => day08,
            9 => day09,
            10 => day10,
            11 => day11,
            12 => day12,
            13 => day13,
            14 => day14,
            15 => day15,
            16 => day16,
            17 => day17,
            18 => day18,
            19 => day19,
            20 => day20,
            21 => day21,
            22 => day22,
            23 => day23,
            24 => day24,
            25 => day25
        );
    };
}
