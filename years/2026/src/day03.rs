pub fn part_one(input: &str) -> Option<u64> {
    let mut lines: Vec<&str> = Vec::new();
    let mut trees_seen_in_this_line = Vec::new();

    let mut total = 0;
    for line in input.trim_ascii().lines() {
        trees_seen_in_this_line.clear();
        let trees = line
            .bytes()
            .enumerate()
            .filter(|&(_, cell)| cell == b'#')
            .map(|(tree, _)| tree);
        for tree in trees {
            for &previous_tree in &trees_seen_in_this_line {
                let distance = tree - previous_tree;
                let has_vertical_pair = |column: usize| {
                    lines.iter().nth_back(distance - 1).is_some_and(|line| {
                        line.as_bytes()
                            .get(column)
                            .is_some_and(|&cell| cell == b'#')
                    })
                };
                if has_vertical_pair(previous_tree) && has_vertical_pair(tree) {
                    total += 1;
                }
            }
            trees_seen_in_this_line.push(tree);
        }
        lines.push(line);
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}
