use std::collections::HashMap;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_distance(pattern_indexes: &HashMap<char, usize>, a: char, b: char) -> usize {
    if pattern_indexes[&a] > pattern_indexes[&b] {
        pattern_indexes[&a] - pattern_indexes[&b]
    } else {
        PATTERN.len() - pattern_indexes[&b] + pattern_indexes[&a]
    }
}

fn pick_next_best_char(
    input_map: &mut HashMap<char, usize>,
    pattern_indexes: &HashMap<char, usize>,
    a: char,
) -> Option<char> {
    let mut i = pattern_indexes[&a];

    for _ in 0..PATTERN.len() {
        if *input_map.get(&PATTERN[i]).unwrap_or(&0) > 0 {
            *input_map.get_mut(&PATTERN[i]).unwrap() -= 1;
            return Some(PATTERN[i]);
        }
        if i == 0 {
            i = PATTERN.len() - 1;
        } else {
            i -= 1;
        }
    }

    None
}

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap()
        .trim()
        .chars()
        .collect::<Vec<_>>();

    let mut input_map = HashMap::new();
    for c in input.clone() {
        *input_map.entry(c).or_insert(0) += 1;
    }

    let pattern_indexes = PATTERN
        .into_iter()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect::<HashMap<_, _>>();

    let mut distance = 0;
    let mut prev = 'r';

    for curr in input {
        distance += get_distance(&pattern_indexes, curr, prev);
        prev = curr;
    }

    println!("{distance}");

    // Part 2
    distance = 0;
    prev = 'r';

    while let Some(curr) = pick_next_best_char(&mut input_map, &pattern_indexes, prev) {
        distance += get_distance(&pattern_indexes, curr, prev);
        prev = curr;
    }

    println!("{distance}");
}
