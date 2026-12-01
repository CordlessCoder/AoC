//! 2015 day 1, from AoCopt.

mod part1;
mod part2;

pub fn part_one(input: &str) -> Option<i32> {
    Some(part1::solution(input))
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(part2::solution(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        crate::check_example(1, 1, part_one);
    }

    #[test]
    fn test_part_two() {
        crate::check_example(1, 2, part_two);
    }
}
