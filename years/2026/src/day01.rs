use std::cmp::{Ordering, Reverse};
use std::fmt::Debug;

const MAX_ID: u16 = 1000;

fn get_highest<const N: usize, T: Ord + Copy + Debug>(mut data: impl Iterator<Item = T>) -> [T; N] {
    // A list of sorted entries
    let mut highest: [_; N] = core::array::from_fn(|_| data.next().unwrap());
    highest.sort_unstable();
    for candidate in data {
        let Some(old) = highest
            .iter()
            .enumerate()
            .rposition(|(_, value)| value < &candidate)
        else {
            continue;
        };
        highest.copy_within(1..=old, 0);
        highest[old] = candidate;
    }
    highest
}

/// Each ID that occurs, as `(count, id)`. IDs index an array, so nothing is hashed, and ties
/// break by ID on every run.
fn by_count(input: &str) -> Option<[u16; MAX_ID as usize]> {
    let mut counts = [0; _];
    for line in input.lines() {
        let id = if let &[hundreds, tens, ones] = line.as_bytes() {
            let dec = |b: u8| b.saturating_sub(b'0') as usize;
            dec(hundreds) * 100 + dec(tens) * 10 + dec(ones)
        } else {
            line.parse().unwrap()
        };
        counts[id] += 1;
    }
    Some(counts)
}

#[derive(Debug, Clone, Copy)]
struct OrderByPart<T, U>(T, U);

impl<T: PartialEq, U> PartialEq for OrderByPart<T, U> {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq(&other.0)
    }
}
impl<T: Eq, U> Eq for OrderByPart<T, U> {}

impl<T: PartialOrd, U> PartialOrd for OrderByPart<T, U> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}
impl<T: Ord, U> Ord for OrderByPart<T, U> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let counts = by_count(input)?;
    let ids = get_highest::<3, _>(
        counts
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, count)| count != 0)
            .map(|(id, count)| OrderByPart(count, id)),
    );
    Some(
        ids.into_iter()
            .map(|OrderByPart(_, id)| id as u64)
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = by_count(input)?;
    let ids = get_highest::<3, _>(
        counts
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, count)| count != 0)
            .map(|(id, count)| OrderByPart(Reverse(count), id)),
    );
    Some(
        ids.into_iter()
            .map(|OrderByPart(_, id)| id as u64)
            .product(),
    )
}
