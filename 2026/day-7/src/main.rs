use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Pointer {
    At(i64, i64),
    Delta(String, i64, i64),
    Between(String, String),
    Mirror(String, String),
}

fn solve(pointers: &HashMap<String, Vec<Pointer>>) -> Option<(i64, i64)> {
    let idx: HashMap<&str, usize> = pointers
        .keys()
        .enumerate()
        .map(|(i, k)| (k.as_str(), i))
        .collect();
    let n = idx.len();
    let mut mat: Vec<Vec<f64>> = Vec::new();

    for (key, list) in pointers {
        let k = idx[key.as_str()];
        for p in list {
            let mut row = vec![0.0; n + 2];
            match p {
                Pointer::At(x, y) => {
                    row[k] = 1.0;
                    row[n] = *x as f64;
                    row[n + 1] = *y as f64;
                }
                Pointer::Delta(from, dx, dy) => {
                    row[k] = 1.0;
                    row[idx[from.as_str()]] = -1.0;
                    row[n] = *dx as f64;
                    row[n + 1] = *dy as f64;
                }
                Pointer::Between(a, b) => {
                    row[k] = 2.0;
                    row[idx[a.as_str()]] = -1.0;
                    row[idx[b.as_str()]] = -1.0;
                }
                Pointer::Mirror(_, _) => continue, // already covered by Between
            }
            mat.push(row);
        }
    }

    let mut pivot_row = 0;
    for col in 0..n {
        let Some((best, _)) = mat[pivot_row..]
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a[col].abs().total_cmp(&b[col].abs()))
        else {
            break;
        };
        if mat[pivot_row + best][col].abs() < 1e-9 {
            continue;
        }
        mat.swap(pivot_row, pivot_row + best);

        let div = mat[pivot_row][col];
        for v in &mut mat[pivot_row] {
            *v /= div;
        }

        let pivot = mat[pivot_row].clone();
        for (r, row) in mat.iter_mut().enumerate() {
            if r == pivot_row || row[col].abs() < 1e-12 {
                continue;
            }
            let factor = row[col];
            for (v, p) in row.iter_mut().zip(&pivot) {
                *v -= factor * p;
            }
        }
        pivot_row += 1;
    }

    let x_col = *idx.get("X")?;
    let row = mat.iter().find(|r| (r[x_col] - 1.0).abs() < 1e-6)?;
    Some((row[n].round() as i64, row[n + 1].round() as i64))
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();

    let mut pointers: HashMap<String, Vec<Pointer>> = HashMap::new();
    for line in input.lines() {
        if line.contains("is at") {
            let parts = line.split(" is at ").collect::<Vec<_>>();
            let coords = parts[1].split(',').collect::<Vec<_>>();
            let (dx, dy) = (
                coords[0].parse::<i64>().unwrap(),
                coords[1].parse::<i64>().unwrap(),
            );
            pointers
                .entry(parts[0].to_string())
                .or_default()
                .push(Pointer::At(dx, dy));
        } else if line.contains("from") {
            let parts = line.split(" is ").collect::<Vec<_>>();
            let next_parts = parts[1].split(" from ").collect::<Vec<_>>();
            let coords = next_parts[0].split(',').collect::<Vec<_>>();
            let dest = next_parts[1];
            let (dx, dy) = (
                coords[0].parse::<i64>().unwrap(),
                coords[1].parse::<i64>().unwrap(),
            );
            pointers
                .entry(parts[0].to_string())
                .or_default()
                .push(Pointer::Delta(dest.to_string(), dx, dy));
            pointers
                .entry(dest.to_string())
                .or_default()
                .push(Pointer::Delta(parts[0].to_string(), -dx, -dy));
        } else if line.contains("is between") {
            let parts = line.split(" is between ").collect::<Vec<_>>();
            let next_parts = parts[1].split(" and ").collect::<Vec<_>>();
            pointers
                .entry(parts[0].to_string())
                .or_default()
                .push(Pointer::Between(
                    next_parts[0].to_string(),
                    next_parts[1].to_string(),
                ));
            pointers
                .entry(next_parts[0].to_string())
                .or_default()
                .push(Pointer::Mirror(
                    parts[0].to_string(),
                    next_parts[1].to_string(),
                ));
            pointers
                .entry(next_parts[1].to_string())
                .or_default()
                .push(Pointer::Mirror(
                    parts[0].to_string(),
                    next_parts[0].to_string(),
                ));
        }
    }

    println!("{:?}", solve(&mut pointers));
}
