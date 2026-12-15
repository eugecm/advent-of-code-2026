use std::collections::{BTreeSet, HashMap};

use eyre::Result;
use nalgebra::{DMatrix, DVector};
use regex::regex;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Location {
    Exact {
        row: i64,
        col: i64,
    },
    RelativeToAnother {
        diff_row: i64,
        diff_col: i64,
        other: String,
    },
    Between {
        left: String,
        right: String,
    },
    AlignedWith {
        close: String,
        far: String,
    },
}

fn parse_location(location: &str) -> (String, Location) {
    let re_exact_location = regex!(r"([A-Z]+) is at ([0-9]+),([0-9]+)");
    if let Some(captures) = re_exact_location.captures(location) {
        let name = captures.get(1).unwrap().as_str().to_string();
        let row: i64 = captures.get(2).unwrap().as_str().parse().unwrap();
        let col: i64 = captures.get(3).unwrap().as_str().parse().unwrap();
        return (name, Location::Exact { row, col });
    }

    let re_relative_location = regex!(r"([A-Z]+) is (\+|-)([0-9]+),(\+|-)([0-9]+) from ([A-Z]+)");
    if let Some(captures) = re_relative_location.captures(location) {
        let name = captures.get(1).unwrap().as_str().to_string();
        let row_sign = captures.get(2).unwrap().as_str();
        let mut diff_row: i64 = captures.get(3).unwrap().as_str().parse().unwrap();
        let col_sign = captures.get(4).unwrap().as_str();
        let mut diff_col: i64 = captures.get(5).unwrap().as_str().parse().unwrap();
        let other = captures.get(6).unwrap().as_str().to_string();

        if row_sign == "-" {
            diff_row = -diff_row;
        }

        if col_sign == "-" {
            diff_col = -diff_col;
        }

        return (
            name,
            Location::RelativeToAnother {
                diff_row,
                diff_col,
                other,
            },
        );
    }

    let re_between_location = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)");
    if let Some(captures) = re_between_location.captures(location) {
        let name = captures.get(1).unwrap().as_str().to_string();
        let left = captures.get(2).unwrap().as_str().to_string();
        let right = captures.get(3).unwrap().as_str().to_string();
        return (name, Location::Between { left, right });
    }

    panic!("'{location}' did not match any regular expression")
}

type LocationByNode = HashMap<String, Location>;
type Graph = HashMap<String, BTreeSet<Location>>;

fn resolve(graph: &LocationByNode, node: &str) -> (i64, i64) {
    let location = graph
        .get(node)
        .unwrap_or_else(|| panic!("{node} not in graph"));
    match location {
        Location::Exact { row, col } => (*row, *col),
        Location::RelativeToAnother {
            diff_row,
            diff_col,
            other,
        } => {
            let (other_row, other_col) = resolve(graph, other.as_str());
            (other_row + diff_row, other_col + diff_col)
        }
        Location::Between { left, right } => {
            let (left_row, left_col) = resolve(graph, left.as_str());
            let (right_row, right_col) = resolve(graph, right.as_str());
            ((left_row + right_row) / 2, (left_col + right_col) / 2)
        }
        Location::AlignedWith { close, far } => {
            let (close_row, close_col) = resolve(graph, close.as_str());
            let (far_row, far_col) = resolve(graph, far.as_str());
            let (delta_row, delta_col) = (close_row - far_row, close_col - far_col);
            (close_row + delta_row, close_col + delta_col)
        }
    }
}

fn solve(g: &Graph, variable: &str) -> String {
    let n_vars = g.len() * 2; // *2 for row and col
    let mut index_of = HashMap::new();
    for (index, node) in g.keys().enumerate() {
        index_of.insert(format!("{node}_ROW"), index * 2);
        index_of.insert(format!("{node}_COL"), index * 2 + 1);
    }
    let irow = |name: &String| -> usize { *index_of.get(&format!("{name}_ROW")).unwrap() };

    let icol = |name: &String| -> usize { *index_of.get(&format!("{name}_COL")).unwrap() };

    let mut equations: Vec<(Vec<(usize, f64)>, f64)> = Vec::new();
    for (node, locations) in g {
        for location in locations {
            match location {
                Location::Exact { row, col } => {
                    equations.push((vec![(irow(node), 1.0)], *row as f64));
                    equations.push((vec![(icol(node), 1.0)], *col as f64));
                }
                Location::RelativeToAnother {
                    diff_row,
                    diff_col,
                    other,
                } => {
                    equations.push((
                        vec![(irow(node), 1.0), (irow(other), -1.0)],
                        *diff_row as f64,
                    ));
                    equations.push((
                        vec![(icol(node), 1.0), (icol(other), -1.0)],
                        *diff_col as f64,
                    ));
                }
                Location::Between { left, right } => {
                    equations.push((
                        vec![(irow(node), 2.0), (irow(left), -1.0), (irow(right), -1.0)],
                        0.0,
                    ));
                    equations.push((
                        vec![(icol(node), 2.0), (icol(left), -1.0), (icol(right), -1.0)],
                        0.0,
                    ));
                }
                Location::AlignedWith { close, far } => {
                    equations.push((
                        vec![
                            (irow(node), 1.0),
                            (irow(close), -1.0),
                            (irow(close), -1.0),
                            (irow(far), 1.0),
                        ],
                        0.0,
                    ));
                    equations.push((
                        vec![
                            (icol(node), 1.0),
                            (icol(close), -1.0),
                            (icol(close), -1.0),
                            (icol(far), 1.0),
                        ],
                        0.0,
                    ));
                }
            }
        }
    }

    let mut m: DMatrix<f64> = DMatrix::zeros(equations.len(), n_vars);
    let mut rhs: DVector<f64> = DVector::zeros(equations.len());
    for (i, (terms, k)) in equations.iter().enumerate() {
        for &(j, coef) in terms {
            m[(i, j)] += coef;
        }
        rhs[i] = *k;
    }

    let x = m.svd(true, true).solve(&rhs, 1e-9).expect("not unique");
    format!(
        "({},{})",
        x[irow(&variable.to_string())],
        x[icol(&variable.to_string())]
    )
}

pub fn a(input: String) -> Result<String> {
    let locations: HashMap<String, Location> = input.lines().map(parse_location).collect();

    let mut equivalent: HashMap<Location, Vec<String>> = HashMap::new();
    for (name, location) in &locations {
        equivalent
            .entry(location.clone())
            .or_default()
            .push(name.clone());
    }

    Ok(format!("{:?}", resolve(&locations, "SHOVEL")))
}

pub fn b(input: String) -> Result<String> {
    let locations = {
        let mut locations: HashMap<String, Vec<Location>> = HashMap::new();
        for line in input.lines() {
            let (node, location) = parse_location(line);
            locations.entry(node).or_default().push(location);
        }
        locations
    };

    let graph = {
        let mut graph: HashMap<String, BTreeSet<Location>> = HashMap::new();
        for (node, locations) in locations {
            for location in locations {
                match location {
                    loc @ Location::Exact { .. } => {
                        graph.entry(node.clone()).or_default().insert(loc);
                    }
                    Location::Between { left, right } => {
                        let mut left = left;
                        let mut right = right;
                        if left > right {
                            (left, right) = (right, left);
                        }
                        graph
                            .entry(node.clone())
                            .or_default()
                            .insert(Location::Between {
                                left: left.clone(),
                                right: right.clone(),
                            });
                        graph
                            .entry(left.clone())
                            .or_default()
                            .insert(Location::AlignedWith {
                                close: node.to_string(),
                                far: right.to_string(),
                            });
                        graph
                            .entry(right.clone())
                            .or_default()
                            .insert(Location::AlignedWith {
                                close: node.to_string(),
                                far: left.to_string(),
                            });
                    }
                    ref loc @ Location::RelativeToAnother {
                        diff_row,
                        diff_col,
                        ref other,
                    } => {
                        graph.entry(other.clone()).or_default().insert(
                            Location::RelativeToAnother {
                                diff_row: -diff_row,
                                diff_col: -diff_col,
                                other: node.clone(),
                            },
                        );
                        graph.entry(node.clone()).or_default().insert(loc.clone());
                    }
                    Location::AlignedWith { .. } => todo!(),
                }
            }
        }

        graph
    };

    Ok(solve(&graph, "X"))
}
