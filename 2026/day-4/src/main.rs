fn is_valid_period(line: &[char], p: usize) -> bool {
    (0..p).all(|j| {
        let mut known: Option<char> = None;
        line.iter().skip(j).step_by(p).all(|&c| {
            if c == '?' {
                return true;
            }
            match known {
                None => {
                    known = Some(c);
                    true
                }
                Some(k) => k == c,
            }
        })
    })
}

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap()
        .split_whitespace()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut ans = 0;
    for line in &input {
        for p in 1..=line.len() {
            if is_valid_period(line, p) {
                ans += p;
                break;
            }
        }
    }

    println!("{ans}");

    // Part 2
    let input = input
        .into_iter()
        .map(|line| line.iter().collect::<String>())
        .collect::<String>()
        .chars()
        .collect::<Vec<_>>();

    ans = 0;
    for p in 1..=input.len() {
        if is_valid_period(&input, p) {
            ans += p;
            break;
        }
    }

    println!("{ans}");
}
