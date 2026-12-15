use eyre::Result;
use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::Write,
};

use regex::regex;

type Location = (usize, usize);

fn to_n(dim: usize, (row, col): Location) -> usize {
    dim * row + col
}

fn to_location(dim: usize, n: usize) -> Location {
    (n / dim, n % dim)
}

#[derive(Debug)]
struct Map {
    data: Vec<char>,
    dim: usize,
}

impl Map {
    fn new(data: Vec<char>, dim: usize) -> Self {
        Self { data, dim }
    }

    fn get(&self, loc: Location) -> char {
        self.data[to_n(self.dim, loc)]
    }

    fn get_n(&self, n: usize) -> char {
        self.data[n]
    }

    fn adjacent(&self, (row, col): Location) -> impl Iterator<Item = usize> {
        let n_rows = self.dim as i64;
        let n_cols = self.dim as i64;
        [(-1_i64, 0_i64), (0, 1), (1, 0), (0, -1)]
            .iter()
            .filter_map(move |(d_row, d_col)| {
                let (adj_row, adj_col) = (row as i64 + d_row, col as i64 + d_col);
                if adj_row < 0 || adj_row == n_rows || adj_col < 0 || adj_col == n_cols {
                    None
                } else {
                    Some(to_n(self.dim, (adj_row as usize, adj_col as usize)))
                }
            })
    }
}

impl From<&str> for Map {
    fn from(value: &str) -> Self {
        let mut rows = Vec::new();
        let mut dim = 0;
        for line in value.trim().lines() {
            dim += 1;
            let cols = line.trim().chars();
            rows.extend(cols);
        }

        Map::new(rows, dim)
    }
}

#[derive(Debug)]
struct Room {
    name: char,

    recursive: Map,
    mundane: Map,
}

impl Room {
    fn get_mundane(&self, n: usize) -> char {
        self.mundane.get_n(n)
    }
    fn get_recursive(&self, n: usize) -> char {
        self.recursive.get_n(n)
    }
}

impl From<&str> for Room {
    fn from(value: &str) -> Self {
        let parts: Vec<_> = value.trim().split("\n\n").collect();

        let name = regex!("Room \"([a-zA-Z0-9])\":")
            .captures(&parts[0])
            .unwrap()
            .get(1)
            .unwrap()
            .as_str()
            .chars()
            .last()
            .unwrap();

        let recursive = Map::from(parts[1]);
        let mundane = Map::from(parts[2]);

        Self {
            name,
            recursive,
            mundane,
        }
    }
}

struct Workshop {
    rooms: HashMap<char, Room>,
    r_dim: usize,
}

impl Workshop {}

pub fn print_70(input: String) -> String {
    let parts: Vec<&str> = input.split("\n\n\n").collect();
    let rooms: HashMap<char, Room> = parts
        .into_iter()
        .map(Room::from)
        .map(|m| (m.name, m))
        .collect();
    let r_dim = rooms.get(&'T').unwrap().recursive.dim;
    let workshop = Workshop { rooms, r_dim };

    let mut out = String::new();
    for row in 0..70 {
        for col in 0..70 {
            let c = at(&workshop, 'T', 10, (row, col));
            let _ = write!(&mut out, "{c}");
        }
        let _ = writeln!(&mut out, "");
    }

    out
}

fn find_path(
    workshop: &Workshop,
    room: char,
    depth: u32,
    from: Location,
    to: Location,
) -> Vec<Location> {
    let mut to_visit = BinaryHeap::new();
    let mut best = HashMap::new();
    let mut parent = HashMap::new();

    let h = |location: Location| -> i64 {
        (to.0.abs_diff(location.0) + to.1.abs_diff(location.1)) as i64
    };

    to_visit.push((0_i64, from, 0_i64));
    best.insert(from, 0);
    parent.insert(from, from);
    let last = loop {
        let Some((_, from, distance)) = to_visit.pop() else {
            return vec![];
        };
        if distance > best.get(&from).copied().unwrap_or(i64::MAX) {
            continue;
        }
        if from == to {
            break from;
        }
        for adjacent in
            adjacent(workshop, depth, from).filter(|a| at(&workshop, room, depth, *a) == '.')
        {
            let distance = distance + 1;
            if distance < best.get(&adjacent).copied().unwrap_or(i64::MAX) {
                best.insert(adjacent, distance);
                parent.insert(adjacent, from);
                to_visit.push((-(h(adjacent) + distance), adjacent, distance));
            }
        }
    };

    let mut path = Vec::new();
    let mut current = last;
    let mut next = parent.get(&current).unwrap();
    while current != *next {
        path.push(current);
        current = *next;
        next = parent.get(&current).unwrap();
    }
    path.push(from);
    path.reverse();
    path
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
enum Side {
    Up,
    Down,
    Left,
    Right,
}

fn sideof(dim: usize, side: Side) -> Location {
    match side {
        Side::Up => (0, dim / 2),
        Side::Down => (dim - 1, dim / 2),
        Side::Left => (dim / 2, 0),
        Side::Right => (dim / 2, dim - 1),
    }
}

fn adjacent(
    workshop: &Workshop,
    depth: u32,
    (row, col): Location,
) -> impl Iterator<Item = Location> {
    let n_rows = workshop.r_dim.pow(depth) as i64;
    let n_cols = workshop.r_dim.pow(depth) as i64;
    [(-1_i64, 0_i64), (0, 1), (1, 0), (0, -1)]
        .iter()
        .filter_map(move |(d_row, d_col)| {
            let (adj_row, adj_col) = (row as i64 + d_row, col as i64 + d_col);
            if adj_row < 0 || adj_row == n_rows || adj_col < 0 || adj_col == n_cols {
                None
            } else {
                Some((adj_row as usize, adj_col as usize))
            }
        })
}

fn at(workshop: &Workshop, start: char, max_depth: u32, (mut row, mut col): Location) -> char {
    let w_dim = workshop.r_dim.pow(max_depth);
    let scale = |depth: u32, n: usize| -> (usize, usize) {
        let cells_per_room = (w_dim / (workshop.r_dim.pow(depth))) / workshop.r_dim;
        (n / cells_per_room, n % cells_per_room)
    };

    let mut room = workshop.rooms.get(&start).unwrap();
    let mut cell = start;
    for depth in 0..max_depth {
        let (new_row, remainder_row) = scale(depth, row);
        let (new_col, remainder_col) = scale(depth, col);
        // println!("new row col: {:?}", (new_row, new_col));
        if depth == max_depth - 1 {
            cell = room.get_mundane(to_n(workshop.r_dim, (new_row, new_col)));
            // println!("cell={cell}");
        } else {
            cell = room.get_recursive(to_n(workshop.r_dim, (new_row, new_col)));
            // println!("cell={cell}");
            room = workshop.rooms.get(&cell).unwrap();
        };
        row = remainder_row;
        col = remainder_col;
    }

    cell
}

fn zoom(
    workshop: &Workshop,
    from_depth: u32,
    to_depth: u32,
    (row, col): Location,
) -> (usize, usize) {
    let from_dim: usize = workshop.r_dim.pow(from_depth);
    let to_dim: usize = workshop.r_dim.pow(to_depth);
    (row * to_dim / from_dim, col * to_dim / from_dim)
}

fn at_map(
    workshop: &Workshop,
    start: char,
    max_depth: u32,
    (mut row, mut col): Location,
) -> (char, char) {
    let w_dim = workshop.r_dim.pow(max_depth);
    let scale = |depth: u32, n: usize| -> (usize, usize) {
        let cells_per_room = (w_dim / (workshop.r_dim.pow(depth))) / workshop.r_dim;
        (n / cells_per_room, n % cells_per_room)
    };

    let mut room = workshop.rooms.get(&start).unwrap();
    let mut cell = start;
    for depth in 0..max_depth {
        let (new_row, remainder_row) = scale(depth, row);
        let (new_col, remainder_col) = scale(depth, col);
        // println!("new row col: {:?}", (new_row, new_col));
        if depth == max_depth - 1 {
            cell = room.get_mundane(to_n(workshop.r_dim, (new_row, new_col)));
            // println!("cell={cell}");
        } else {
            cell = room.get_recursive(to_n(workshop.r_dim, (new_row, new_col)));
            // println!("cell={cell}");
            room = workshop.rooms.get(&cell).unwrap();
        };
        row = remainder_row;
        col = remainder_col;
    }

    (cell, room.name)
}

pub fn dim(workshop: &Workshop, depth: u32) -> usize {
    workshop.r_dim.pow(depth)
}

type Cache = HashMap<(char, u32, Side, Side), Option<usize>>;
pub fn cost_for(
    workshop: &Workshop,
    cache: &mut Cache,
    room: char,
    (from, to): (Side, Side),
    depth: u32,
) -> Option<usize> {
    use Side::*;
    if let Some(cost) = cache.get(&(room, depth, from, to)).copied() {
        return cost;
    };

    let (solution_cells, solution_path) = {
        let level = 2; // Where we find the answer

        let start = sideof(dim(&workshop, level), from);
        let end = sideof(dim(&workshop, level), to);
        let path = find_path(&workshop, room, level, start, end);
        assert!(!path.is_empty(), "path is empty for {room}, depth={level}, start={start:?}, end={end:?}, from={from:?}, to={to:?}");
        let mut visited_cells: Vec<(char, Location)> = path
            .iter()
            .filter_map(|p| {
                let (_, room) = at_map(&workshop, room, level, *p);
                let loc = zoom(&workshop, level, level - 1, *p);
                Some((room, loc))
            })
            .collect();
        let solution = {
            visited_cells.dedup();
            let mut sol = Vec::new();
            let (room, mut current_position) = visited_cells[0];
            sol.push((room, from));
            for (room, loc @ (to_row, to_col)) in &visited_cells[1..] {
                let (from_row, from_col) = current_position;
                let side = if from_col < *to_col {
                    Right
                } else if from_col > *to_col {
                    Left
                } else if from_row < *to_row {
                    Down
                } else if from_row > *to_row {
                    Up
                } else {
                    panic!("unexpected state");
                };
                let (last_room, _) = visited_cells.last().unwrap();
                sol.push((*last_room, side));
                let side_to = match side {
                    Up => Down,
                    Down => Up,
                    Left => Right,
                    Right => Left,
                };
                sol.push((*room, side_to));
                current_position = *loc;
            }
            let (last_room, _) = sol.last().unwrap();
            sol.push((*last_room, to));

            let mut grouped = Vec::new();
            for chunk in sol.chunks(2) {
                let (room, from) = chunk[0];
                let (_, to) = chunk[1];
                grouped.push((room, (from, to)));
            }
            grouped
        };
        (solution, path)
    };

    assert!(!solution_cells.is_empty());

    // Base case
    let answer = if depth == 2 {
        solution_path.len()
    } else {
        // println!("computing {room} {} ({from:?} {to:?}) {solution_path:?}\n need {solution_cells:?}", depth-1);
        solution_cells
            .iter()
            .map(|(room, (from, to))| {
                cost_for(workshop, cache, *room, (*from, *to), depth - 1).unwrap_or_else(|| {
                    panic!(
                        "no level found. For room {room}, {from:?} {to:?}, depth={}",
                        depth - 1
                    )
                })
            })
            .sum()
    };

    cache.insert((room, depth, from, to), Some(answer));
    Some(answer)
}

pub fn a(input: String) -> Result<String> {
    use Side::*;
    let parts: Vec<&str> = input.split("\n\n\n").collect();
    let rooms: HashMap<char, Room> = parts
        .into_iter()
        .map(Room::from)
        .map(|m| (m.name, m))
        .collect();
    let r_dim = rooms.get(&'t').unwrap().recursive.dim;
    let workshop = Workshop { rooms, r_dim };
    let mut cache = HashMap::new();

    let mut out = String::new();
    for row in 0..25 {
        for col in 0..25 {
            let c = at(&workshop, 't', 2, (row, col));
            let _ = write!(&mut out, "{c}");
        }
        let _ = writeln!(&mut out, "");
    }
    println!("{out}");

    let cost = cost_for(&workshop, &mut cache, 'T', (Left, Right), 10).map(|c| c - 1) ;
    Ok(format!("{cost:?}"))
}

#[test]
fn test_expansion() {
    let expected = r#"
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
###.##..###..###..#####.####.##..###..#####.####.####.##..###..#####.#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.#####..###..###..##.####.#####..###..##.####.####.#####..###..##.###
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..###..###..####.###..##..###..###..####..##..###..###..###..####..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###..###..###.####..####..###..###..##..####..###..###..###..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..##..####..###..###..##..###..###..####..##..###..###..###..####..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..####..##..###..###..####..###..###..##..####..###..###..###..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..####.###..##..#####.####.###..##..###..###..#####.###..##..###..##
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###.####..####..##.####.####..####..###..###..##.####..####..###..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
###.###..###..####.###..##..#####.##..###..#####.##..#####.##..###..##
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.####..###..###.####..####..##.#####..###..##.#####..##.#####..###..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
"#
    .trim();
    let input = include_str!("12-example.txt");
    let output = print_70(input.to_string());
    let output_lines: Vec<_> = output.lines().collect();
    for (i, line) in expected.lines().enumerate() {
        assert_eq!(line, output_lines[i], "line {i} doesn't match");
    }
}
