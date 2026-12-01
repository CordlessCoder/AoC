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
        assert_eq!(part_one(&crate::example_part(1, 1)), Some(3));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&crate::example_part(1, 2)), Some(5));
    }
}
