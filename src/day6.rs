use std::collections::{HashMap, HashSet, VecDeque};

use eyre::Result;
use regex::Regex;

fn parse_lights(input: &str) -> Result<HashMap<usize, HashSet<usize>>> {
    let re = Regex::new(r"([0-9]+)-([0-9]+)(.*)").unwrap();
    let mut neighbours = HashMap::<usize, HashSet<usize>>::new();

    for line in input.lines() {
        for (_, [left, right, others]) in re.captures_iter(line).map(|c| c.extract()) {
            let mut adjacent = Vec::<usize>::new();
            let left: usize = left.parse()?;

            adjacent.push(right.parse()?);
            if !others.is_empty() {
                for other in others[1..].split(',') {
                    adjacent.push(other.parse()?);
                }
            }

            for neighbour in adjacent {
                neighbours.entry(left).or_default().insert(neighbour);
                neighbours.entry(neighbour).or_default().insert(left);
            }
        }
    }

    Ok(neighbours)
}

fn find_path(adjacency: &HashMap<usize, HashSet<usize>>, from: usize, to: usize) -> Vec<usize> {
    let mut path = Vec::new();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    let mut parent_of = HashMap::new();

    seen.insert(from);
    queue.push_back(from);

    while !queue.is_empty() {
        let node = queue.pop_front().unwrap();
        let neighbours = adjacency.get(&node).unwrap();
        for neighbour in neighbours.iter() {
            if *neighbour == to {
                path.push(*neighbour);
                path.push(node);
                let mut node = node;
                while let Some(parent) = parent_of.get(&node) {
                    path.push(*parent);
                    node = *parent;
                }
                path.reverse();
                return path;
            } else {
                if !seen.contains(neighbour) {
                    seen.insert(*neighbour);
                    parent_of.insert(neighbour, node);
                    queue.push_back(*neighbour);
                }
            }
        }
    }

    path
}

pub fn get_2026(
    adjacency: &HashMap<usize, HashSet<usize>>,
    top_left: usize,
    top_right: usize,
    bottom_left: usize,
    bottom_right: usize,
) -> Option<(usize, usize)> {
    let needles = [1, 2, 3, 2026];
    let mut position_of = HashMap::new();
    let left = find_path(adjacency, top_left, bottom_left);
    let right = find_path(adjacency, top_right, bottom_right);
    for (row, (left_id, right_id)) in left.iter().zip(right.iter()).enumerate() {
        // Very slow, but should be ok for the input
        let path = find_path(adjacency, *left_id, *right_id);
        for (col, elem) in path.iter().enumerate() {
            if needles.contains(elem) {
                position_of.insert(*elem, (row, col));
            }

            if position_of.len() == needles.len() {
                // We found everything
                break;
            }
        }
    }

    let distance = |from: usize, to: usize| -> (i64, i64) {
        let (from_row, from_col) = position_of.get(&from).unwrap();
        let (to_row, to_col) = position_of.get(&to).unwrap();
        let diff_row = *from_row as i64 - *to_row as i64;
        let diff_col = *from_col as i64 - *to_col as i64;
        (diff_row, diff_col)
    };

    if distance(1, 2) == (18, -29) && distance(2, 3) == (-27, 24) && distance(3, 1) == (9, 5) {
        // This is the right rotation
        let (ref_row, ref_col) = (47, 30);
        let (delta_row, delta_col) = distance(1, 2026);
        let row_2026 = ref_row as i64 - delta_row;
        let col_2026 = ref_col as i64 - delta_col;
        Some((row_2026 as usize, col_2026 as usize))
    } else {
        None
    }
}

pub fn b(input: String) -> Result<String> {
    let neighbours = parse_lights(input.as_str())?;
    let mut corners = Vec::<usize>::new();
    for (left, _) in neighbours.iter().filter(|(_, v)| v.len() == 2) {
        corners.push(*left);
    }

    for i in 0..corners.len() {
        let top_left_id = corners[i];
        let mut other_corners = Vec::new();
        for offset in 1..=3 {
            let other_corner_id = corners[(i + offset) % 4];
            let path = find_path(&neighbours, top_left_id, other_corner_id);
            other_corners.push((other_corner_id, path));
        }
        other_corners.sort_by_key(|(_, path)| path.len());
        for (top_right_index, bottom_left_index, bottom_right_index) in [(0, 1, 2), (1, 0, 2)] {
            let (top_right_id, _) = other_corners[top_right_index];
            let (bottom_left_id, _) = other_corners[bottom_left_index];
            let (bottom_right_id, _) = other_corners[bottom_right_index];
            if let Some(position) = get_2026(
                &neighbours,
                top_left_id,
                top_right_id,
                bottom_left_id,
                bottom_right_id,
            ) {
                return Ok(format!("{position:?}"));
            }
        }
    }

    Ok(String::new())
}

pub fn a(input: String) -> Result<String> {
    let mut neighbours = parse_lights(input.as_str())?;
    let mut queue = VecDeque::<usize>::new();

    for (left, _) in neighbours.iter().filter(|(_, v)| v.len() == 2) {
        queue.push_back(*left);
    }

    while !queue.is_empty() && neighbours.len() > 1 {
        let n_extremes = queue.len();
        for _ in 0..n_extremes {
            let node = queue.pop_front().unwrap();
            let adjacent = neighbours[&node].clone();
            for neighbour in adjacent {
                let neighbours_of_neighbour = neighbours.get_mut(&neighbour).unwrap();
                neighbours_of_neighbour.remove(&node);
                if neighbours_of_neighbour.len() == 2 {
                    queue.push_back(neighbour);
                }
            }
            neighbours.remove(&node);
        }
    }

    Ok(neighbours.keys().next().unwrap().to_string())
}

#[test]
fn example_a() {
    let input = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    assert_eq!(a(input.to_string()).unwrap(), "6".to_string())
}
