fn is_square_p1(grid: &[Vec<char>], row: usize, left_col: usize, right_col: usize) -> bool {
    let delta = right_col - left_col;
    if row + delta >= grid.len() {
        return false;
    }
    grid[row + delta][left_col] == '#' && grid[row + delta][right_col] == '#'
}

fn is_square_p2(
    grid: &[Vec<char>],
    left_row: usize,
    left_col: usize,
    right_row: usize,
    right_col: usize,
) -> bool {
    let delta_row = right_row - left_row;
    let delta_col = right_col - left_col;

    if left_row + delta_col >= grid.len()
        || left_col < delta_row
        || right_row + delta_col >= grid.len()
        || right_col < delta_row
    {
        return false;
    }

    grid[left_row + delta_col][left_col - delta_row] == '#'
        && grid[right_row + delta_col][right_col - delta_row] == '#'
}

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap()
        .split_whitespace()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut positions = Vec::new();
    for line in input.iter() {
        let mut line_positions = Vec::new();
        for (j, char) in line.iter().enumerate() {
            if *char == '#' {
                line_positions.push(j);
            }
        }
        positions.push(line_positions);
    }

    let mut squares = 0;
    for (row, line_positions) in positions.iter().enumerate() {
        for j_left in 0..line_positions.len() {
            for j_right in j_left + 1..line_positions.len() {
                if is_square_p1(&input, row, line_positions[j_left], line_positions[j_right]) {
                    squares += 1;
                }
            }
        }
    }

    println!("{squares}");

    // Part 2

    squares = 0;
    for left_row in 0..positions.len() {
        for left_col in &positions[left_row] {
            for right_row in left_row..positions.len() {
                for right_col in &positions[right_row] {
                    if right_col <= left_col {
                        continue;
                    }

                    if is_square_p2(&input, left_row, *left_col, right_row, *right_col) {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("{squares}");
}
