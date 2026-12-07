use std::collections::{HashMap, HashSet, VecDeque};

fn distance_to_edge(graph: &HashMap<&str, HashSet<&str>>, curr: &str) -> usize {
    let mut visited = HashSet::new();
    visited.insert(curr);

    let mut deque = VecDeque::new();
    deque.push_back(curr);

    let mut distance = 0;
    while let Some(curr) = deque.pop_front() {
        if graph[&curr].len() != 4 {
            break;
        }

        for neighbor in &graph[&curr] {
            if visited.insert(neighbor) {
                deque.push_back(neighbor);
            }
        }

        distance += 1;
    }

    distance
}

fn fill_in(
    graph: &HashMap<&str, HashSet<&str>>,
    grid: &mut [Vec<Option<String>>],
    placed: &mut HashSet<String>,
    i: usize,
    j: usize,
) {
    let expected_deg = 4
        - usize::from(i == 0 || i == grid.len() - 1)
        - usize::from(j == 0 || j == grid[i].len() - 1);

    let mut neighbors = Vec::new();

    for (di, dj) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let (ni, nj) = (i as isize + di, j as isize + dj);
        if ni < 0 || nj < 0 || ni >= grid.len() as isize || nj >= grid[i].len() as isize {
            continue;
        }

        if let Some(ref neighbor) = grid[ni as usize][nj as usize] {
            neighbors.push(graph[neighbor.as_str()].clone())
        }
    }

    let mut candidates = neighbors[0].clone();
    for neighbor in neighbors.iter().skip(1) {
        candidates = candidates.intersection(neighbor).cloned().collect();
    }

    let chosen = candidates
        .into_iter()
        .find(|&c| !placed.contains(c) && graph[c].len() == expected_deg)
        .expect("no valid candidate found")
        .to_string();

    placed.insert(chosen.clone());
    grid[i][j] = Some(chosen);
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();

    let mut graph: HashMap<_, HashSet<_>> = HashMap::new();

    for line in input.split_whitespace() {
        let parts = line.split('-').collect::<Vec<_>>();
        for dst in parts[1].split(',') {
            graph.entry(parts[0]).or_default().insert(dst);
            graph.entry(dst).or_default().insert(parts[0]);
        }
    }

    let mut max = 0;
    let mut max_node = "";

    for node in graph.keys() {
        let distance = distance_to_edge(&graph, node);
        if distance > max {
            max = distance;
            max_node = node;
        }
    }

    println!("{max_node}: {max}");

    // Part 2
    let size = (graph.len() as f64).sqrt() as usize;
    let mut grid = vec![vec![None; size]; size];
    let mut placed = HashSet::new();

    for (node, neighbors) in &graph {
        if neighbors.len() == 2 {
            let mut neighbors = neighbors.iter();
            let n1 = neighbors.next().unwrap().to_string();
            let n2 = neighbors.next().unwrap().to_string();

            grid[0][0] = Some(node.to_string());
            grid[0][1] = Some(n1.clone());
            grid[1][0] = Some(n2.clone());

            placed.insert(node.to_string());
            placed.insert(n1);
            placed.insert(n2);
            break;
        }
    }

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j].is_some() {
                continue;
            }

            fill_in(&graph, &mut grid, &mut placed, i, j);
        }
    }

    for (i, row) in grid.into_iter().enumerate() {
        for (j, element) in row.into_iter().enumerate() {
            let element = element.unwrap();
            if ["1", "2", "3", "2026"].contains(&element.as_str()) {
                println!("[{i}][{j}]: {element}");
            }
        }
    }
}
