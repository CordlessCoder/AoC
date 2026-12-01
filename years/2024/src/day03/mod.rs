//! 2024 day 3, from AoCopt.

mod part1;
mod part2;

pub fn part_one(input: &str) -> Option<u32> {
    Some(part1::solution(input))
}

pub fn part_two(input: &str) -> Option<u32> {
    Some(part2::solution(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        crate::check_example(3, 1, part_one);
    }

    #[test]
    fn test_part_two() {
        crate::check_example(3, 2, part_two);
    }
}
