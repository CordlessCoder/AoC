//! Advent of Code 2024.

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;

/// Every day here is solved by `cargo solve` and `cargo all`. The bracketed cases are the ones
/// `cargo time` and the benchmark targets measure; see `aoc_harness::registry`.
#[macro_export]
macro_rules! registry {
    ($then:path) => {
        $then! {
            krate: $crate,
            year: 2024,
            days: [
                1 => day01 [part1(1) = part_one, part2(2) = part_two],
                2 => day02 [part1(1) = part_one, part2(2) = part_two],
                3 => day03 [part1(1) = part_one, part2(2) = part_two],
                4 => day04 [part1(1) = part_one, part2(2) = part_two],
                5 => day05 [part1(1) = part_one, part2(2) = part_two, part1_striped_monkey(1) = part_one_striped_monkey, part2_striped_monkey(2) = part_two_striped_monkey],
                6 => day06 [part1(1) = part_one],
                7 => day07 [part1(1) = part_one, part2(2) = part_two],
                8 => day08 [part1(1) = part_one, part2(2) = part_two],
                9 => day09 [part1(1) = part_one, part2(2) = part_two],
                10 => day10 [part1(1) = part_one, part2(2) = part_two],
            ],
        }
    };
}

registry!(aoc_harness::define_year);
