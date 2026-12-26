//! 2022 day 1, from AoC2022.

pub fn part_one(input: &str) -> Option<i32> {
    elves(input).into_iter().max()
}

pub fn part_two(input: &str) -> Option<i32> {
    let mut elves = elves(input);
    elves.sort();
    Some(elves.iter().rev().take(3).fold(0, |acc, x| acc + x))
}

fn elves(input: &str) -> Vec<i32> {
    let mut acc = Vec::new();
    for line in input.lines() {
        match line.trim().parse::<i32>() {
            Ok(n) => {
                if let Some(value) = acc.last_mut() {
                    *value += n
                } else {
                    acc.push(n)
                };
            }
            Err(_) => acc.push(0),
        };
    }
    acc
}
