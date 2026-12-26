//! Advent of Code 2022.

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day08;

/// Every day here is solved by `cargo solve` and `cargo all`. The bracketed cases are the ones
/// `cargo time` and the benchmark targets measure; see `aoc_harness::registry`.
#[macro_export]
macro_rules! registry {
    ($then:path) => {
        $then! {
            krate: $crate,
            year: 2022,
            days: [
                1 => day01 [part1(1) = part_one, part2(2) = part_two],
                2 => day02 [part2(2) = part_two],
                3 => day03 [part1(1) = part_one, part2(2) = part_two],
                4 => day04 [part1(1) = part_one, part2(2) = part_two],
                5 => day05 [part1(1) = part_one, part2(2) = part_two],
                6 => day06 [
                    part1(1) = part_one,
                    part1_b3nny(1) = part_one_b3nny,
                    part1_kappa(1) = part_one_kappa,
                    part1_allison(1) = part_one_allison,
                    part2(2) = part_two,
                    part2_b3nny(2) = part_two_b3nny,
                    part2_kappa(2) = part_two_kappa,
                    part2_allison(2) = part_two_allison,
                ],
                8 => day08 [parse(parse) = parse, part1(1) = part_one],
            ],
        }
    };
}

registry!(aoc_harness::define_year);
