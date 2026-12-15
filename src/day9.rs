use std::{
    collections::{BTreeSet, BinaryHeap, HashMap, HashSet},
    fmt::{Display, Write},
};

use eyre::Result;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Ord, PartialOrd)]
enum Trace {
    Vertical,
    Horizontal,
    BelowLeftCorner,
    BelowRightCorner,
    AboveRightCorner,
    AboveLeftCorner,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
enum Tile {
    Obstruction,
    Unknown,
    Trace(Trace),
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        use self::Trace::*;
        use Tile::*;

        match value {
            '#' => Obstruction,
            '.' => Unknown,
            '|' => Trace(Vertical),
            '-' => Trace(Horizontal),
            'F' => Trace(BelowRightCorner),
            '7' => Trace(BelowLeftCorner),
            'L' => Trace(AboveRightCorner),
            'J' => Trace(AboveLeftCorner),
            tile => panic!("unknown tile {tile}"),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use self::Trace::*;
        use Tile::*;

        match self {
            Obstruction => f.write_char('#'),
            Unknown => f.write_char('.'),
            Trace(Vertical) => f.write_char('|'),
            Trace(Horizontal) => f.write_char('-'),
            Trace(BelowRightCorner) => f.write_char('F'),
            Trace(BelowLeftCorner) => f.write_char('7'),
            Trace(AboveRightCorner) => f.write_char('L'),
            Trace(AboveLeftCorner) => f.write_char('J'),
        }
    }
}

type Location = (usize, usize);
trait LocationExt {
    fn is_above(&self, other: &Location) -> bool;
    fn is_below(&self, other: &Location) -> bool;
    fn is_right_of(&self, other: &Location) -> bool;
    fn is_left_of(&self, other: &Location) -> bool;
}
impl LocationExt for Location {
    fn is_above(&self, other: &Location) -> bool {
        self.0 < other.0
    }

    fn is_below(&self, other: &Location) -> bool {
        self.0 > other.0
    }

    fn is_right_of(&self, other: &Location) -> bool {
        self.1 > other.1
    }

    fn is_left_of(&self, other: &Location) -> bool {
        self.1 < other.1
    }
}

struct Circuit {
    grid: Vec<Vec<Tile>>,
    by_type: HashMap<Tile, BTreeSet<Location>>,
    size: usize,
}

impl Circuit {
    fn new_from_grid(grid: Vec<Vec<Tile>>) -> Self {
        let size = grid[0].len(); // Assuming square and at least one element
        let mut by_type = HashMap::<Tile, BTreeSet<Location>>::default();
        for row in 0..size {
            for col in 0..size {
                by_type
                    .entry(grid[row][col])
                    .or_default()
                    .insert((row, col));
            }
        }
        Self {
            grid,
            by_type,
            size,
        }
    }

    fn get(&self, (row, col): Location) -> Tile {
        self.grid[row][col]
    }

    fn set(&mut self, (row, col): Location, tile: Tile) {
        let old = self.grid[row][col];
        self.by_type.entry(old).or_default().remove(&(row, col));
        self.by_type.entry(tile).or_default().insert((row, col));
        self.grid[row][col] = tile;
    }

    fn adjacent(&self, (row, col): Location) -> impl Iterator<Item = Location> {
        let size = self.size as i64;
        [(-1_i64, 0_i64), (0, 1), (1, 0), (0, -1)]
            .iter()
            .filter_map(move |(delta_row, delta_col)| {
                let row_i64 = row as i64;
                let col_i64 = col as i64;

                let o_row = row_i64 + delta_row;
                let o_col = col_i64 + delta_col;

                if o_row < 0 || o_row == size || o_col < 0 || o_col == size {
                    None
                } else {
                    Some((o_row as usize, o_col as usize))
                }
            })
    }

    fn can_connect(
        &self,
        here @ (from_row, from_col): Location,
        t @ (to_row, to_col): Location,
    ) -> bool {
        use self::Trace::*;
        use Tile::*;

        if from_row != to_row && from_col != to_col {
            return false; // We can't connect if we're diagonal
        }

        let to = self.get(t);

        if t.is_right_of(&here) {
            to == Trace(Horizontal) || to == Trace(AboveLeftCorner) || to == Trace(BelowLeftCorner)
        } else if t.is_left_of(&here) {
            to == Trace(Horizontal)
                || to == Trace(AboveRightCorner)
                || to == Trace(BelowRightCorner)
        } else if t.is_below(&here) {
            to == Trace(Vertical) || to == Trace(AboveLeftCorner) || to == Trace(AboveRightCorner)
        } else if t.is_above(&here) {
            to == Trace(Vertical) || to == Trace(BelowLeftCorner) || to == Trace(BelowRightCorner)
        } else {
            panic!("can't happen");
        }
    }

    fn print_time(&self) -> usize {
        let mut total = 0;
        for row in 0..self.size {
            for col in 0..self.size {
                let tile = self.get((row, col));
                let base = match tile {
                    Tile::Obstruction | Tile::Unknown => 0,
                    Tile::Trace(trace) => match trace {
                        Trace::Vertical => 2,
                        Trace::Horizontal => 3,
                        Trace::BelowRightCorner => 5,
                        Trace::BelowLeftCorner => 7,
                        Trace::AboveRightCorner => 11,
                        Trace::AboveLeftCorner => 13,
                    },
                };

                let factor = (row + 1) + (1000 * col);
                total += base * factor;
            }
        }

        total
    }

    fn connecting_tiles(&self, loc @ (row, col): Location) -> [Location; 2] {
        match self.get(loc) {
            Tile::Obstruction => panic!("obstruction"),
            Tile::Unknown => panic!("unknown"),
            Tile::Trace(trace) => match trace {
                Trace::Vertical => [(row + 1, col), (row - 1, col)],
                Trace::Horizontal => [(row, col - 1), (row, col + 1)],
                Trace::BelowRightCorner => [(row + 1, col), (row, col + 1)],
                Trace::BelowLeftCorner => [(row + 1, col), (row, col - 1)],
                Trace::AboveRightCorner => [(row - 1, col), (row, col + 1)],
                Trace::AboveLeftCorner => [(row - 1, col), (row, col - 1)],
            },
        }
    }

    fn len_cycle(&self, start: Location) -> usize {
        let next = |previous: Location, loc: Location| -> Location {
            let nexts = self.connecting_tiles(loc);
            if previous == nexts[0] {
                nexts[1]
            } else {
                nexts[0]
            }
        };

        let mut len = 1;

        let mut previous = start;
        let mut current = {
            let possible_next = self.connecting_tiles(start)[0];
            if !self.can_connect(previous, possible_next) {
                // Next tile is not connected
                return 0;
            };

            possible_next
        };

        while current != start {
            len += 1;
            let new_next = next(previous, current);
            if !self.can_connect(current, new_next) {
                // Next tile is not connected
                return 0;
            };

            previous = current;
            current = new_next;
        }

        len
    }

    fn first_damaged(&self) -> Option<Location> {
        let mut heap = BinaryHeap::new();
        let unknowns = self.by_type.get(&Tile::Unknown).unwrap();
        for location in unknowns {
            let total_connectable = self
                .adjacent(*location)
                .filter(|adj| self.can_connect(*location, *adj))
                .count();
            if total_connectable == 2 {
                return Some(*location);
            }
            let center = self.size / 2;
            let distance = (location.0 as i64 - center as i64).abs()
                + (location.1 as i64 - center as i64).abs();
            heap.push((distance, *location));
        }
        heap.pop().map(|(_, location)| location)
    }

    fn deduce_one(&self, location: Location) -> Option<Tile> {
        let options = self.deduce_tile(location);
        if options.len() == 1 {
            Some(options[0])
        } else {
            None
        }
    }

    fn deduce_tile(&self, here @ (row, col): Location) -> Vec<Tile> {
        use self::Trace::*;
        use Tile::Unknown;

        // Easy case, I'm at a corner
        let max = self.size - 1;
        if here == (0, 0) {
            return vec![Tile::Trace(BelowRightCorner)];
        } else if here == (0, max) {
            return vec![Tile::Trace(BelowLeftCorner)];
        } else if here == (max, 0) {
            return vec![Tile::Trace(AboveRightCorner)];
        } else if here == (max, max) {
            return vec![Tile::Trace(AboveLeftCorner)];
        }

        let mut possibilities = HashSet::<Trace>::from_iter([
            Horizontal,
            Vertical,
            BelowRightCorner,
            BelowLeftCorner,
            AboveRightCorner,
            AboveLeftCorner,
        ]);

        // Case top edge
        if row == 0 {
            possibilities.retain(|v| [Horizontal, BelowLeftCorner, BelowRightCorner].contains(v));
        }

        // Case bottom edge
        if row == max {
            possibilities.retain(|v| [Horizontal, AboveLeftCorner, AboveRightCorner].contains(v));
        }

        // Case left edge
        if col == 0 {
            possibilities.retain(|v| [Vertical, AboveRightCorner, BelowRightCorner].contains(v));
        }

        // Case right edge
        if col == max {
            possibilities.retain(|v| [Vertical, AboveLeftCorner, BelowLeftCorner].contains(v));
        }

        // Check possibilities depending on neighbours
        for neighbour in self.adjacent(here) {
            let other = self.get(neighbour);
            if neighbour.is_above(&here) {
                let possible = [Vertical, AboveRightCorner, AboveLeftCorner];
                if self.can_connect(here, neighbour) {
                    possibilities.retain(|v| possible.contains(v));
                } else if other != Unknown {
                    possibilities.retain(|v| !possible.contains(v));
                }
            }

            if neighbour.is_right_of(&here) {
                let possible = [Horizontal, AboveRightCorner, BelowRightCorner];
                if self.can_connect(here, neighbour) {
                    possibilities.retain(|v| possible.contains(v));
                } else if other != Unknown {
                    possibilities.retain(|v| !possible.contains(v));
                }
            }

            if neighbour.is_below(&here) {
                let possible = [Vertical, BelowRightCorner, BelowLeftCorner];
                if self.can_connect(here, neighbour) {
                    possibilities.retain(|v| possible.contains(v));
                } else if other != Unknown {
                    possibilities.retain(|v| !possible.contains(v));
                }
            }

            if neighbour.is_left_of(&here) {
                let possible = [Horizontal, AboveLeftCorner, BelowLeftCorner];
                if self.can_connect(here, neighbour) {
                    possibilities.retain(|v| possible.contains(v));
                } else if other != Unknown {
                    possibilities.retain(|v| !possible.contains(v));
                }
            }
        }

        let mut result = Vec::from_iter(possibilities.iter().map(|t| Tile::Trace(*t)));
        result.sort();
        result
    }
}

fn heuristic_sort(
    _circuit: &Circuit,
    current: Location,
    previous: Location,
    mut candidates: Vec<Tile>,
) -> Vec<Tile> {
    // We're "pulled" to the top
    if previous.is_above(&current) {
        candidates.reverse();
    }

    candidates
}

impl Display for Circuit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            for col in row {
                write!(f, "{col}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn parse_circuit(s: &str) -> Circuit {
    let mut rows = Vec::new();
    for line in s.trim().lines() {
        let row = Vec::from_iter(line.trim().chars().map(Tile::from));
        rows.push(row);
    }

    Circuit::new_from_grid(rows)
}

fn populate(mut circuit: Circuit) -> Circuit {
    let mut changes = 1;
    while changes > 0 {
        changes = 0;
        for i in 0..circuit.size {
            for j in 0..circuit.size {
                let tile = circuit.get((i, j));
                if tile == Tile::Unknown
                    && let Some(t) = circuit.deduce_one((i, j))
                {
                    circuit.set((i, j), t);
                    changes += 1;
                }
            }
        }
    }

    circuit
}

fn backtrack(
    circuit: &mut Circuit,
    pending: &mut HashSet<Location>,
    max_len_circuit: usize,
    here: Location,
) -> bool {
    if pending.is_empty() {
        return true;
    }

    let nearby: Vec<Location> = circuit
        .adjacent(here)
        .filter(|adj| circuit.can_connect(here, *adj))
        .collect();
    let candidates = if nearby.len() == 1 {
        heuristic_sort(circuit, here, nearby[0], circuit.deduce_tile(here))
    } else {
        circuit.deduce_tile(here)
    };
    for candidate in candidates {
        circuit.set(here, candidate);
        pending.remove(&here);

        // println!("trying {here:?}:\n{circuit}");

        // Check if valid
        let is_valid_placement = {
            // If it connects two other traces, then it can't create a circuit (unless it's the final circuit)
            let is_free = circuit
                .connecting_tiles(here)
                .iter()
                .any(|t| circuit.get(*t) == Tile::Unknown);
            if !is_free {
                // Might have created a circuit
                let this_circuit_len = circuit.len_cycle(here);
                if this_circuit_len == max_len_circuit {
                    // We found a solution
                    return true;
                }
                if this_circuit_len > 0 && this_circuit_len != max_len_circuit {
                    // If we create a circuit here, means the circuit is wrong somewhere else
                    circuit.set(here, Tile::Unknown);
                    pending.insert(here);
                    return false;
                } else {
                    true
                }
            } else {
                true
            }
        };

        if !is_valid_placement {
            circuit.set(here, Tile::Unknown);
            pending.insert(here);
            // Try the next placement
            continue;
        }

        // let next_locations: Vec<_> = circuit
        //     .connecting_tiles(here)
        //     .into_iter()
        //     .filter(|t| pending.contains(t))
        //     .collect();
        // for next in next_locations {
        //     let found = backtrack(circuit, pending, max_len_circuit, next);
        //     if found {
        //         return true;
        //     }
        // }

        // If there are no next locations, then just grab the next unknown tile
        let Some(next) = circuit.first_damaged() else {
            // We're in an invalid state
            // Undo
            circuit.set(here, Tile::Unknown);
            pending.insert(here);
            return false;
        };

        let found = backtrack(circuit, pending, max_len_circuit, next);
        if found {
            return true;
        }

        // Undo
        circuit.set(here, Tile::Unknown);
        pending.insert(here);
    }

    false
}

fn close_circuit(mut circuit: Circuit) -> Circuit {
    let start = circuit.first_damaged().unwrap();
    println!("will start at {start:?}");
    let mut obstructions = 0;
    let mut damaged = {
        let mut total = HashSet::new();
        for row in 0..circuit.size {
            for col in 0..circuit.size {
                let tile = circuit.get((row, col));
                if tile == Tile::Unknown {
                    total.insert((row, col));
                } else if tile == Tile::Obstruction {
                    obstructions += 1;
                }
            }
        }
        total
    };

    println!("there are {} damaged", damaged.len());
    let max_len_circuit = circuit.size * circuit.size - obstructions;
    if !backtrack(&mut circuit, &mut damaged, max_len_circuit, start) {
        println!("could not find a solution");
    }

    circuit
}

pub fn a(input: String) -> Result<String> {
    let circuit = parse_circuit(&input);
    let circuit = populate(circuit);

    Ok(circuit.print_time().to_string())
}

pub fn b(input: String) -> Result<String> {
    let circuit = parse_circuit(&input);
    let circuit = populate(circuit);
    let circuit = close_circuit(circuit);

    Ok(circuit.print_time().to_string())
}

#[test]
fn test_example_a() {
    let input = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;
    let expected = r#"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"#;

    let before = parse_circuit(&input);
    let after = populate(before);
    assert_eq!(expected, format!("{after}").trim());
    assert_eq!(1853455, after.print_time());
}

// 8203509161 is too low

#[test]
fn test_example_b0() {
    let input = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;
    let expected = r#"F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J"#;

    let circuit = parse_circuit(&input);
    let circuit = populate(circuit);
    let circuit = close_circuit(circuit);
    assert_eq!(expected, format!("{circuit}").trim());
    assert_eq!(2663193, circuit.print_time());
}

#[test]
fn test_example_b1() {
    let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;
    let expected = r#"F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ"#;

    let circuit = parse_circuit(&input);
    let circuit = populate(circuit);
    let circuit = close_circuit(circuit);

    assert_eq!(expected, format!("{circuit}").trim());
    assert_eq!(662985, circuit.print_time());
}
