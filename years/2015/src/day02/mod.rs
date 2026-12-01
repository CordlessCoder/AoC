//! 2015 day 2, from AoCopt.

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
        assert_eq!(part_one(&crate::example(2)), Some(101));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&crate::example(2)), Some(48));
    }
}
