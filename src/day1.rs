use std::{
    cmp,
    collections::{BinaryHeap, HashMap},
};

use eyre::Result;

pub fn a(input: String) -> Result<String> {
    let mut counts = HashMap::<usize, usize>::new();
    for line in input.lines() {
        let container_id: usize = line.trim().parse().unwrap();
        *counts.entry(container_id).or_default() += 1;
    }

    let mut heap = BinaryHeap::from_iter(counts.iter().map(|(k, v)| (v, k)));
    let mut result = 1_usize;
    for _ in 0..3 {
        let (_, container_id) = heap.pop().unwrap();
        result *= container_id;
    }
    Ok(format!("{result}"))
}

pub fn b(input: String) -> Result<String> {
    let mut counts = HashMap::<usize, usize>::new();
    for line in input.lines() {
        let container_id: usize = line.trim().parse().unwrap();
        *counts.entry(container_id).or_default() += 1;
    }

    let mut heap = BinaryHeap::from_iter(counts.iter().map(|(k, v)| (cmp::Reverse(v), k)));
    let mut result = 1_usize;
    for _ in 0..3 {
        let (_, container_id) = heap.pop().unwrap();
        result *= container_id;
    }
    Ok(format!("{result}"))
}

#[test]
fn example_a() -> Result<()> {
    let example = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;
    assert_eq!("186276".to_string(), a(example.to_string())?);
    Ok(())
}
