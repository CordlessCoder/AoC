type Map<K, V> = std::collections::HashMap<K, V>;

fn get_counts(input: &str) -> Vec<(u32, u32)> {
    let counts = input
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|v| v.parse().unwrap())
        .fold(Map::new(), |mut acc, x| {
            *acc.entry(x).or_default() += 1;
            acc
        });
    counts.into_iter().collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = get_counts(input);
    let last_3 = counts.len() - 3;
    counts.select_nth_unstable_by_key(last_3, |&(_, count)| count);
    Some(
        counts
            .iter()
            .skip(last_3)
            .map(|&(id, _)| id as u64)
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = get_counts(input);
    counts.select_nth_unstable_by_key(2, |&(_, count)| count);
    Some(counts.iter().take(3).map(|&(id, _)| id as u64).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&crate::example(1));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&crate::example(1));
        assert_eq!(result, None);
    }
}
