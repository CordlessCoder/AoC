use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use binary_heap_plus::BinaryHeap;

#[derive(Debug, Clone, Copy)]
struct Pos {
    pub x: u64,
    pub y: u64,
    pub z: u64,
}

impl Pos {
    pub fn distance_squared(&self, other: Self) -> u64 {
        let Self { x, y, z } = *self;
        let x = other.x.abs_diff(x);
        let y = other.y.abs_diff(y);
        let z = other.z.abs_diff(z);
        x * x + y * y + z * z
    }
}

fn input_iter(input: &str) -> impl Iterator<Item = Pos> {
    input.lines().map(|line| {
        let mut elements = line.split(',').map(|n| n.parse().unwrap());
        let [x, y, z] = core::array::from_fn(|_| elements.next().unwrap());
        Pos { x, y, z }
    })
}

/// The puzzle joins the 1000 closest pairs, but only 10 in its 20-box example.
fn connection_count(boxes: usize) -> usize {
    if boxes <= 20 { 10 } else { 1000 }
}

pub fn part_one(input: &str) -> Option<u64> {
    let positions: Vec<Pos> = input_iter(input).collect();
    let mut groups: Vec<Rc<Cell<usize>>> =
        (0..positions.len()).map(Cell::new).map(Rc::new).collect();
    let mut connections: Vec<(usize, usize)> = (1..positions.len())
        .flat_map(|max| (0..max).map(move |min| (min, max)))
        .collect();
    let count = connection_count(positions.len());
    let sort_key = |&(a, b): &(usize, usize)| positions[a].distance_squared(positions[b]);
    connections.select_nth_unstable_by_key(count, sort_key);
    connections.truncate(count);
    connections.sort_unstable_by_key(sort_key);
    for (first_idx, second_idx) in connections.into_iter().take(count) {
        let [first, second] = groups.get_disjoint_mut([first_idx, second_idx]).unwrap();
        let (min, max) = if first.get() < second.get() {
            (first, second)
        } else {
            (second, first)
        };
        let max_val = max.get();
        let min_val = min.get();
        max.set(min_val);
        *max = min.clone();
        if let Ok([first, second, old_group]) =
            groups.get_disjoint_mut([first_idx, second_idx, max_val])
        {
            let min = (old_group).min(second).min(first).clone();
            let min_val = min.get();
            old_group.set(min_val);
            *old_group = min.clone();
            first.set(min_val);
            *first = min.clone();
            second.set(min_val);
            *second = min;
        };
    }
    let mut circuit_sizes: BTreeMap<usize, usize> = BTreeMap::new();
    for ref_idx in 0..groups.len() {
        let ref_pos_and_group = groups[ref_idx].clone();
        let broadcasted_pos = groups[ref_pos_and_group.get()].clone();
        groups[ref_idx].set(broadcasted_pos.get());
        groups[ref_idx] = broadcasted_pos.clone();
        *circuit_sizes.entry(broadcasted_pos.get()).or_default() += 1;
    }
    let mut largest_sizes = std::collections::BinaryHeap::from_iter(circuit_sizes.into_values());
    let mut product = 1;
    for _ in 0..3 {
        let size = largest_sizes.pop().unwrap();
        product *= size as u64;
    }
    Some(product)
}

struct UnionFind {
    parents: Vec<usize>,
    sets: usize,
}

impl UnionFind {
    pub fn new(size: usize) -> Self {
        Self {
            parents: (0..size).collect(),
            sets: size,
        }
    }
    #[expect(unused)]
    pub fn siblings(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }
    pub fn find(&mut self, element: usize) -> usize {
        let root = self.parents[element];
        if root != element {
            let rep = self.find(root);
            self.parents[element] = rep;
            return rep;
        }
        root
    }
    pub fn join(&mut self, a: usize, b: usize) {
        let a_rep = self.find(a);
        let b_rep = self.find(b);
        if a_rep == b_rep {
            return;
        }
        self.sets -= 1;
        self.parents[a_rep] = b_rep;
    }
    pub fn sets(&self) -> usize {
        self.sets
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let positions: Vec<Pos> = input_iter(input).collect();
    let sort_key =
        |&(a, b): &(usize, usize)| u64::MAX - positions[a].distance_squared(positions[b]);
    let mut connections = BinaryHeap::new_by_key(sort_key);
    for connection in (1..positions.len()).flat_map(|max| (0..max).map(move |min| (min, max))) {
        connections.push(connection);
    }
    let mut sets = UnionFind::new(positions.len());
    let mut last_connection = (0, 0);
    for (first_idx, second_idx) in connections.into_iter_sorted() {
        sets.join(first_idx, second_idx);
        if sets.sets() == 1 {
            last_connection = (first_idx, second_idx);
            break;
        }
    }
    let a = positions[last_connection.0];
    let b = positions[last_connection.1];
    Some(a.x * b.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&crate::example(8));
        assert_eq!(result, Some(40));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&crate::example(8));
        assert_eq!(result, Some(25272));
    }
}
