//! 2023 day 4, from AoCopt.

mod part1;

pub fn part_one(input: &str) -> Option<u32> {
    Some(part1::solve(input))
}

/// AoCopt's d4p2 was a copy of part 1, and part 2 was never solved.
pub fn part_two(_input: &str) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&crate::example(4)), Some(13));
    }
}
