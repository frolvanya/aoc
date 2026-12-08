#![feature(trim_prefix_suffix)]

fn char_at(seed: &[char], mut pos: usize) -> char {
    let l0 = seed.len();
    while pos >= l0 {
        let d = pos - l0;

        let mut n = (((2 * d) as f64).sqrt() as usize).max(1);
        while n * (n + 1) / 2 <= d {
            n += 1;
        }
        while (n - 1) * n / 2 > d {
            n -= 1;
        }

        let offset = d - (n - 1) * n / 2;
        pos = (2 * n - 2) - offset;
    }
    seed[pos]
}

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(|line| line.to_string())
        .collect::<Vec<_>>();

    let seed = input[0].trim_prefix("Seed: ").chars().collect::<Vec<_>>();
    let password_start = input[1]
        .trim_prefix("Password start: ")
        .parse::<usize>()
        .unwrap()
        // Part 2
        + 100_000_000_000_000;
    let password_len = input[2]
        .trim_prefix("Password length: ")
        .parse::<usize>()
        .unwrap();

    let password: String = (password_start - 1..password_start + password_len - 1)
        .map(|pos| char_at(&seed, pos))
        .collect();

    println!("{password}");
}
