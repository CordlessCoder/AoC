//! Advent of Code 2023.

#![cfg_attr(feature = "nightly", feature(portable_simd))]

pub mod day01;
pub mod day02;
pub mod day04;

/// Every day here is solved by `cargo solve` and `cargo all`. The bracketed cases are the ones
/// `cargo time` and the benchmark targets measure; see `aoc_harness::registry`.
#[macro_export]
macro_rules! registry {
    ($then:path) => {
        $then! {
            krate: $crate,
            year: 2023,
            days: [
                1 => day01 [
                    part1(1) = part_one,
                    part1_onepass(1) = part_one_onepass,
                    part1_manual_simd(1) = part_one_manual_simd,
                    #[cfg(feature = "nightly")]
                    part1_stdsimd(1) = part_one_stdsimd,
                    part1_regex(1) = part_one_regex,
                    part1_iterative(1) = part_one_iterative,
                ],
                2 => day02 [part1(1) = part_one, part2(2) = part_two],
                4 => day04 [part1(1) = part_one],
            ],
        }
    };
}

registry!(aoc_harness::define_year);
