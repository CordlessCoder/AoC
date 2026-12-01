//! 2024 day 5, from AoCopt.

mod part1;
mod part1_striped_monkey;
mod part2;
mod part2_striped_monkey;

pub fn part_one(input: &str) -> Option<u32> {
    Some(part1::solution(input))
}

pub fn part_two(input: &str) -> Option<u32> {
    Some(part2::solution(input))
}

pub fn part_one_striped_monkey(input: &str) -> Option<usize> {
    Some(part1_striped_monkey::solution(input))
}

pub fn part_two_striped_monkey(input: &str) -> Option<usize> {
    Some(part2_striped_monkey::solution(input))
}
