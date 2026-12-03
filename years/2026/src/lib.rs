//! Advent of Code 2026.

pub mod day01;
pub mod day02;
pub mod day03;

/// Every day here is solved by `cargo solve` and `cargo all`. The bracketed cases are the ones
/// `cargo time` and the benchmark targets measure; see `aoc_harness::registry`.
#[macro_export]
macro_rules! registry {
    ($then:path) => {
        $then! {
            krate: $crate,
            year: 2026,
            days: [
                1 => day01 [
                    part1(1) = part_one,
                    part2(2) = part_two,
                ],
                2 => day02 [
                    part1(1) = part_one,
                    part2(2) = part_two,
                ],
                3 => day03 [],
            ],
        }
    };
}

registry!(aoc_harness::define_year);
