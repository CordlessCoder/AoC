//! 2015 day 14, from AoCopt.

mod part1;

pub fn part_one(input: &str) -> Option<u32> {
    Some(part1::solve(input, 2503))
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_solve() {
        assert_eq!(part1::solve(&crate::example(14), 1000), 1120);
    }
}
