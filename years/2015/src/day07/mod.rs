//! 2015 day 7, from AoCopt.

mod part1;
mod part2;

pub fn part_one(input: &str) -> Option<u16> {
    Some(part1::solution(input))
}

pub fn part_two(input: &str) -> Option<u16> {
    Some(part2::solution(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    // The puzzle's example circuit has no wire `a`, so the example file adds
    // `3 -> b` and `b LSHIFT 2 -> a` to it.
    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&crate::example(7)), Some(12));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&crate::example(7)), Some(48));
    }
}
