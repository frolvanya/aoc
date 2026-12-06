use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap()
        .split_whitespace()
        .map(|line| line.parse().unwrap())
        .collect::<Vec<u128>>();

    let mut map = HashMap::new();
    for number in input {
        *map.entry(number).or_insert(0) += 1;
    }
    let mut sorted = map.into_iter().collect::<Vec<(_, _)>>();
    sorted.sort_by_key(|(_, x)| *x);

    // Part 1
    println!(
        "{:?}",
        sorted[sorted.len() - 3].0 * sorted[sorted.len() - 2].0 * sorted[sorted.len() - 1].0
    );

    // Part 2
    println!("{:?}", sorted[0].0 * sorted[1].0 * sorted[2].0);
}
