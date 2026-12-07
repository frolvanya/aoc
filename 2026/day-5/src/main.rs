use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

#[derive(Debug, Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Change { old: usize, new: usize },
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            Ok(Button::Octal)
        } else if s == "[bksp]" {
            Ok(Button::Backspace)
        } else if s.starts_with("[*") {
            Ok(Button::Multiply(s[2..s.len() - 1].parse().unwrap()))
        } else if s.starts_with("[/") {
            Ok(Button::Divide(s[2..s.len() - 1].parse().unwrap()))
        } else if s.contains("->") {
            let mut parts = s[1..s.len() - 1]
                .split("->")
                .map(|part| part.parse().unwrap());
            Ok(Button::Change {
                old: parts.next().unwrap(),
                new: parts.next().unwrap(),
            })
        } else {
            Ok(Button::Append(s[1..s.len() - 1].parse().unwrap()))
        }
    }
}

fn apply(number: usize, button: &Button, cap: Option<usize>) -> usize {
    let res = match button {
        Button::Append(new) => number * 10 + new,
        Button::Multiply(new) => number * new,
        Button::Divide(new) => number / new,
        Button::Change { old, new } => {
            if number == 0 && *old == 0 {
                return *new;
            }

            let mut number = number;
            let mut new_number = String::new();
            while number > 0 {
                let digit = number % 10;
                if digit == *old {
                    new_number.push_str(&new.to_string());
                } else {
                    new_number.push_str(&digit.to_string());
                }
                number /= 10;
            }

            new_number
                .chars()
                .rev()
                .collect::<String>()
                .parse()
                .unwrap_or_default()
        }
        Button::Octal => {
            let mut number = number;
            let mut octal = String::new();
            while number > 0 {
                octal.push_str(&(number % 8).to_string());
                number /= 8;
            }
            octal
                .chars()
                .rev()
                .collect::<String>()
                .parse()
                .unwrap_or_default()
        }
        Button::Backspace => number / 10,
    };

    if let Some(cap) = cap
        && res < cap
    {
        res
    } else {
        number
    }
}

fn combinations(
    buttons: &[Button],
    selected_button: Option<&Button>,
    mut curr: usize,
    visited: &mut HashSet<usize>,
    depth: usize,
) {
    visited.insert(curr);

    if let Some(button) = selected_button {
        curr = apply(curr, button, None);
    }
    if depth == 0 {
        return;
    }

    for button in buttons {
        combinations(buttons, Some(button), curr, visited, depth - 1);
    }
}

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap()
        .split_ascii_whitespace()
        .map(|button_str| button_str.parse().unwrap())
        .collect::<Vec<Button>>();

    let mut visited = HashSet::new();
    combinations(&input, None, 0, &mut visited, 3);
    println!("{}", visited.iter().sum::<usize>());

    // Part 2
    visited.clear();
    let mut deque = VecDeque::new();
    deque.push_back(0);
    while let Some(next) = deque.pop_front() {
        for button in &input {
            let res = apply(next, button, Some(10_000));
            if visited.insert(res) {
                deque.push_back(res);
            }
        }
    }
    println!("{}", visited.iter().sum::<usize>());
}
