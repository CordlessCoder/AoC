/// Each ID that occurs, as `(count, id)`. IDs index an array, so nothing is hashed, and ties
/// break by ID on every run.
fn by_count(input: &str) -> Vec<(u32, u32)> {
    let mut counts = Vec::new();
    for line in input.lines() {
        let id = if let &[hundreds, tens, ones] = line.as_bytes() {
            let dec = |b: u8| b.saturating_sub(b'0') as usize;
            dec(hundreds) * 100 + dec(tens) * 10 + dec(ones)
        } else {
            line.parse().unwrap()
        };
        if id >= counts.len() {
            counts.resize(id + 1, 0);
        }
        counts[id] += 1;
    }
    (0u32..)
        .zip(counts)
        .filter(|&(_, count)| count > 0)
        .map(|(id, count)| (count, id))
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = by_count(input);
    let cut = counts.len().checked_sub(3)?;
    counts.select_nth_unstable(cut);
    Some(counts[cut..].iter().map(|&(_, id)| u64::from(id)).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = by_count(input);
    if counts.len() < 3 {
        return None;
    }
    counts.select_nth_unstable(2);
    Some(counts[..3].iter().map(|&(_, id)| u64::from(id)).product())
}
