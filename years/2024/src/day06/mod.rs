//! 2024 day 6, from AoCopt.

mod part1;

pub fn part_one(input: &str) -> Option<usize> {
    Some(part1::solution(input))
}

/// AoCopt's d6p2 was a copy of part 1, and part 2 was never solved.
pub fn part_two(_input: &str) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&crate::example(6)), Some(41));
    }
}
