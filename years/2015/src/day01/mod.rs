//! 2015 day 1, from AoCopt.

mod part1;
mod part2;

pub fn part_one(input: &str) -> Option<i32> {
    Some(part1::solution(input))
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(part2::solution(input))
}
