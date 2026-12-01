//! 2024 day 5, from AoCopt.

mod part1;
mod part2;
mod part1_striped_monkey;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&crate::example(5)), Some(143));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&crate::example(5)), Some(123));
    }

    #[test]
    fn test_part_one_striped_monkey() {
        assert_eq!(part_one_striped_monkey(&crate::example(5)), Some(143));
    }

    #[test]
    fn test_part_two_striped_monkey() {
        assert_eq!(part_two_striped_monkey(&crate::example(5)), Some(123));
    }
}
