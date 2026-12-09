// fn deduce(grid: &mut [Vec<char>], i: usize, j: usize) {
//     if grid[i][j] != '.' {
//         return;
//     }
//
//     let must_up = i > 0 && ['|', 'F', '7'].contains(&grid[i - 1][j]);
//     let must_down = i < grid.len() - 1 && ['|', 'L', 'J'].contains(&grid[i + 1][j]);
//     let must_left = j > 0 && ['-', 'F', 'L'].contains(&grid[i][j - 1]);
//     let must_right = j < grid[i].len() - 1 && ['-', '7', 'J'].contains(&grid[i][j + 1]);
//
//     let initial_trace = grid[i][j];
//     let mut valid_options = 0;
//     if i > 0
//         && i < grid.len() - 1
//         && ['.', '|', 'F', '7'].contains(&grid[i - 1][j])
//         && ['.', '|', 'L', 'J'].contains(&grid[i + 1][j])
//         && !must_left
//         && !must_right
//     {
//         valid_options += 1;
//         grid[i][j] = '|';
//     }
//     if j > 0
//         && j < grid[i].len() - 1
//         && ['.', '-', 'F', 'L'].contains(&grid[i][j - 1])
//         && ['.', '-', '7', 'J'].contains(&grid[i][j + 1])
//         && !must_up
//         && !must_down
//     {
//         valid_options += 1;
//         grid[i][j] = '-';
//     }
//     if i < grid.len() - 1
//         && j < grid[i].len() - 1
//         && ['.', '|', 'L', 'J'].contains(&grid[i + 1][j])
//         && ['.', '-', '7', 'J'].contains(&grid[i][j + 1])
//         && !must_up
//         && !must_left
//     {
//         valid_options += 1;
//         grid[i][j] = 'F';
//     }
//     if i < grid.len() - 1
//         && j > 0
//         && ['.', '|', 'L', 'J'].contains(&grid[i + 1][j])
//         && ['.', '-', 'F', 'L'].contains(&grid[i][j - 1])
//         && !must_up
//         && !must_right
//     {
//         valid_options += 1;
//         grid[i][j] = '7';
//     }
//     if i > 0
//         && j < grid[i].len() - 1
//         && ['.', '|', 'F', '7'].contains(&grid[i - 1][j])
//         && ['.', '-', '7', 'J'].contains(&grid[i][j + 1])
//         && !must_down
//         && !must_left
//     {
//         valid_options += 1;
//         grid[i][j] = 'L';
//     }
//     if i > 0
//         && j > 0
//         && ['.', '|', 'F', '7'].contains(&grid[i - 1][j])
//         && ['.', '-', 'F', 'L'].contains(&grid[i][j - 1])
//         && !must_down
//         && !must_right
//     {
//         valid_options += 1;
//         grid[i][j] = 'J';
//     }
//
//     if valid_options == 1 {
//         for (di, dj) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
//             let (ni, nj) = (i as isize + di, j as isize + dj);
//             if ni >= 0
//                 && ni < grid.len() as isize
//                 && nj >= 0
//                 && nj < grid[ni as usize].len() as isize
//             {
//                 deduce(grid, ni as usize, nj as usize);
//             }
//         }
//     } else {
//         grid[i][j] = initial_trace;
//     }
// }

fn dirs(ch: char) -> [(isize, isize); 2] {
    match ch {
        '|' => [(-1, 0), (1, 0)],
        '-' => [(0, -1), (0, 1)],
        'F' => [(1, 0), (0, 1)],
        '7' => [(1, 0), (0, -1)],
        'L' => [(-1, 0), (0, 1)],
        'J' => [(-1, 0), (0, -1)],
        _ => unreachable!(),
    }
}

fn creates_small_loop(
    grid: &[Vec<char>],
    start_i: usize,
    start_j: usize,
    ch: char,
    total_traces: usize,
) -> bool {
    let (mut di, mut dj) = dirs(ch)[0];
    let (mut i, mut j) = (start_i, start_j);
    let mut len = 1;

    loop {
        let (ni, nj) = (i as isize + di, j as isize + dj);
        if ni < 0 || ni >= grid.len() as isize || nj < 0 || nj >= grid[0].len() as isize {
            return false;
        }
        let (ni, nj) = (ni as usize, nj as usize);
        if (ni, nj) == (start_i, start_j) {
            return len < total_traces;
        }
        let next = grid[ni][nj];
        if next == '.' || next == '#' {
            return false;
        }
        let [d1, d2] = dirs(next);
        let back = (-di, -dj);
        let next_dir = if d1 == back {
            d2
        } else if d2 == back {
            d1
        } else {
            return false;
        };
        i = ni;
        j = nj;
        di = next_dir.0;
        dj = next_dir.1;
        len += 1;
    }
}

fn valid_shapes(grid: &[Vec<char>], i: usize, j: usize, total_traces: usize) -> Vec<char> {
    let must_up = i > 0 && ['|', 'F', '7'].contains(&grid[i - 1][j]);
    let must_down = i < grid.len() - 1 && ['|', 'L', 'J'].contains(&grid[i + 1][j]);
    let must_left = j > 0 && ['-', 'F', 'L'].contains(&grid[i][j - 1]);
    let must_right = j < grid[i].len() - 1 && ['-', '7', 'J'].contains(&grid[i][j + 1]);

    let mut options = Vec::new();
    if i > 0
        && i < grid.len() - 1
        && ['.', '|', 'F', '7'].contains(&grid[i - 1][j])
        && ['.', '|', 'L', 'J'].contains(&grid[i + 1][j])
        && !must_left
        && !must_right
        && !creates_small_loop(grid, i, j, '|', total_traces)
    {
        options.push('|');
    }
    if j > 0
        && j < grid[i].len() - 1
        && ['.', '-', 'F', 'L'].contains(&grid[i][j - 1])
        && ['.', '-', '7', 'J'].contains(&grid[i][j + 1])
        && !must_up
        && !must_down
        && !creates_small_loop(grid, i, j, '-', total_traces)
    {
        options.push('-');
    }
    if i < grid.len() - 1
        && j < grid[i].len() - 1
        && ['.', '|', 'L', 'J'].contains(&grid[i + 1][j])
        && ['.', '-', '7', 'J'].contains(&grid[i][j + 1])
        && !must_up
        && !must_left
        && !creates_small_loop(grid, i, j, 'F', total_traces)
    {
        options.push('F');
    }
    if i < grid.len() - 1
        && j > 0
        && ['.', '|', 'L', 'J'].contains(&grid[i + 1][j])
        && ['.', '-', 'F', 'L'].contains(&grid[i][j - 1])
        && !must_up
        && !must_right
        && !creates_small_loop(grid, i, j, '7', total_traces)
    {
        options.push('7');
    }
    if i > 0
        && j < grid[i].len() - 1
        && ['.', '|', 'F', '7'].contains(&grid[i - 1][j])
        && ['.', '-', '7', 'J'].contains(&grid[i][j + 1])
        && !must_down
        && !must_left
        && !creates_small_loop(grid, i, j, 'L', total_traces)
    {
        options.push('L');
    }
    if i > 0
        && j > 0
        && ['.', '|', 'F', '7'].contains(&grid[i - 1][j])
        && ['.', '-', 'F', 'L'].contains(&grid[i][j - 1])
        && !must_down
        && !must_right
        && !creates_small_loop(grid, i, j, 'J', total_traces)
    {
        options.push('J');
    }
    options
}

fn deduce(grid: &mut [Vec<char>], i: usize, j: usize, total_traces: usize) -> bool {
    if grid[i][j] != '.' {
        return true;
    }

    let options = valid_shapes(grid, i, j, total_traces);
    if options.is_empty() {
        return false;
    }
    if options.len() == 1 {
        grid[i][j] = options[0];
        for (di, dj) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            let (ni, nj) = (i as isize + di, j as isize + dj);
            if ni >= 0
                && ni < grid.len() as isize
                && nj >= 0
                && nj < grid[ni as usize].len() as isize
                && !deduce(grid, ni as usize, nj as usize, total_traces)
            {
                return false;
            }
        }
    }
    true
}

fn solve(grid: &mut Vec<Vec<char>>, total_traces: usize) -> bool {
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if !deduce(grid, i, j, total_traces) {
                return false;
            }
        }
    }

    let mut best: Option<(usize, usize, Vec<char>)> = None;
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] == '.' {
                let opts = valid_shapes(grid, i, j, total_traces);
                if opts.is_empty() {
                    return false;
                }
                if best.as_ref().is_none_or(|b| opts.len() < b.2.len()) {
                    best = Some((i, j, opts));
                }
            }
        }
    }

    let Some((bi, bj, opts)) = best else {
        return true;
    };

    for ch in opts {
        let mut next = grid.clone();
        next[bi][bj] = ch;
        if solve(&mut next, total_traces) {
            *grid = next;
            return true;
        }
    }
    false
}

fn main() {
    let mut input = std::fs::read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    // for j in 0..input[0].len() {
    //     for i in 0..input.len() {
    //         deduce(&mut input, i, j);
    //     }
    // }

    let total_traces = input.iter().flatten().filter(|&&c| c != '#').count();
    solve(&mut input, total_traces);

    let mut time = 0;
    for (i, row) in input.iter().enumerate() {
        for (j, trace) in row.iter().enumerate() {
            let base_time = match trace {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            time += base_time * (1 + i + j * 1000);
        }
    }
    println!("{time}");
}
