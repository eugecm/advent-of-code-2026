use std::{
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt::{Display, Write},
};

use eyre::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl From<char> for Direction {
    fn from(value: char) -> Self {
        match value {
            'U' => Self::Up,
            'D' => Self::Down,
            'L' => Self::Left,
            'R' => Self::Right,
            _ => panic!("unknown"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Cell {
    Crystal,
    Shelter,
    Empty,
    Robot,
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Crystal,
            '.' => Self::Empty,
            'S' => Self::Shelter,
            '@' => Self::Robot,
            _ => unimplemented!(),
        }
    }
}

type Location = (usize, usize);
type Robot = (usize, Location);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Map {
    cells: Vec<Vec<Cell>>,
    shelters: Vec<Location>,
    robots: Vec<Robot>,
}

impl Map {
    fn new(mut cells: Vec<Vec<Cell>>) -> Self {
        let mut robots = Vec::new();
        for row in 0..cells.len() {
            for col in 0..cells[row].len() {
                if cells[row][col] == Cell::Robot {
                    robots.push((robots.len(), (row, col)));
                    cells[row][col] = Cell::Empty;
                }
            }
        }

        let mut map = Self {
            cells,
            robots,
            shelters: Vec::new(),
        };

        let mut shelters = Vec::new();
        for (_, location) in &map.robots {
            let path = find_shelter(&map, *location);
            shelters.push(*path.first().unwrap());
        }

        map.shelters = shelters;
        map
    }

    fn get(&self, (row, col): Location) -> Cell {
        self.cells[row][col]
    }

    fn adjacent(&self, (row, col): Location) -> impl Iterator<Item = Location> {
        let n_rows = self.cells.len() as i64;
        let n_cols = self.cells[0].len() as i64;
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

    fn move_robot(&mut self, (id, (row, col)): Robot, direction: Direction) -> bool {
        let n_rows = self.cells.len() as i64;
        let n_cols = self.cells[0].len() as i64;
        let (drow, dcol) = match direction {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        };
        let (nrow, ncol) = (row as i64 + drow, col as i64 + dcol);
        if nrow < 0 || nrow == n_rows || ncol < 0 || ncol == n_cols {
            return false;
        }

        let new_position = (nrow as usize, ncol as usize);

        if self.get(new_position) != Cell::Crystal {
            self.robots[id] = (id, new_position);
            return true;
        }

        false
    }

    fn broadcast(&mut self, direction: Direction) -> bool {
        let mut any_moved = false;
        for robot in &self.robots.clone() {
            let moved = self.move_robot(*robot, direction);
            any_moved = any_moved || moved;
        }

        any_moved
    }

    fn robots_in_shelter(&self) -> bool {
        self.robots
            .iter()
            .all(|robot| self.get(robot.1) == Cell::Shelter)
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.cells.len() {
            for col in 0..self.cells[row].len() {
                let mut c = match self.cells[row][col] {
                    Cell::Crystal => '#',
                    Cell::Shelter => 'S',
                    Cell::Empty => '.',
                    Cell::Robot => '@',
                };
                if self.robots.iter().any(|r| r.1 == (row, col)) {
                    c = '@';
                }
                f.write_char(c)?;
            }
            println!();
        }
        Ok(())
    }
}

struct State<T> {
    score: i64,
    inner: T,
}

impl<T> PartialEq for State<T> {
    fn eq(&self, other: &Self) -> bool {
        self.score == other.score
    }
}

impl<T> Eq for State<T> {}

impl<T> PartialOrd for State<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.score.partial_cmp(&other.score)
    }
}

impl<T> Ord for State<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.score.cmp(&other.score)
    }
}

fn find_shelter(map: &Map, from: Location) -> Vec<Location> {
    if map.get(from) == Cell::Shelter {
        return Vec::new();
    }

    let mut parent = HashMap::new();
    let mut visited = HashSet::new();
    let mut to_visit = VecDeque::new();

    parent.insert(from, from);
    visited.insert(from);
    to_visit.push_back(from);
    let mut shelter_location = None;

    while shelter_location.is_none() {
        let location = to_visit.pop_front().unwrap();
        for neighbour in map.adjacent(location) {
            let tile = map.get(neighbour);
            if tile == Cell::Shelter {
                parent.insert(neighbour, location);
                shelter_location = Some(neighbour);
                break;
            }
            if tile == Cell::Empty && !visited.contains(&neighbour) {
                visited.insert(neighbour);
                parent.insert(neighbour, location);
                to_visit.push_back(neighbour);
            }
        }
    }

    let mut path = Vec::new();
    let mut current = shelter_location.unwrap();
    let mut next = parent.get(&current).copied().unwrap();
    while current != next {
        path.push(current);
        current = next;
        next = parent.get(&current).copied().unwrap();
    }

    path
}

fn parse_map(input: &str) -> Map {
    let mut rows = Vec::new();
    for line in input.trim().lines() {
        let cols = line.trim().chars().map(Cell::from).collect();
        rows.push(cols)
    }

    Map::new(rows)
}

fn solve_map(map: &Map) -> usize {
    let mut total_moves = 0;
    for (_id, start) in &map.robots {
        let path = find_shelter(map, *start);
        total_moves += path.len();
    }

    total_moves
}

fn heuristic(map: &Map) -> i64 {
    //solve_map(&map) as i64
    // let mut values = Vec::new();
    let mut value = 0;
    // for ((_, robot), shelter) in map.robots.iter().zip(map.shelters.iter()) {
    // let distance = (shelter.0 as i64 - robot.0 as i64).abs() + (shelter.0 as i64 - robot.0 as i64).abs();
    // value = value.max(distance);
    // }
    for (_id, start) in &map.robots {
        let path = find_shelter(map, *start);
        value = value.max(path.len());
    }
    //values.iter().sum::<i64>() / values.len() as i64
    value as i64
}

fn solve_map_b(map: &Map) -> usize {
    use Direction::*;
    let mut to_visit = BinaryHeap::new();
    let mut best = HashMap::<String, i64>::new();

    let key = |map: &Map| -> String {
        let mut key = String::new();
        for robot in &map.robots {
            key.push_str(&format!("({robot:?})"));
        }
        key
    };

    let id = key(map);
    to_visit.push(State {
        score: -heuristic(map),
        inner: (map.clone(), Vec::new(), id.clone()),
    });
    best.insert(id, 0);

    let steps = 'outer: loop {
        let State {
            inner: (map, steps, id),
            ..
        } = to_visit
            .pop()
            .expect("can't visit anymore but objective not found");
        if steps.len() as i64 > best.get(&id).copied().unwrap_or_default() {
            continue;
        }

        // Are we done?
        if map.robots_in_shelter() {
            break 'outer steps;
        }
        //println!("popped with score={score}; steps={steps:?}; map=\n{map}");
        for direction in [Up, Down, Left, Right] {
            let (map, steps, id) = {
                let mut map = map.clone();
                if !map.broadcast(direction) {
                    continue;
                };
                let id = key(&map);

                let mut steps = steps.clone();
                steps.push(direction);

                (map, steps, id)
            };
            if (steps.len() as i64) < best.get(&id).copied().unwrap_or(i64::MAX) {
                best.insert(id.clone(), steps.len() as i64);
                to_visit.push(State {
                    score: -heuristic(&map) - steps.len() as i64,
                    inner: (map, steps, id),
                });
            }
        }
    };

    // println!("SOLUTION: {steps:?}");
    // let mut map = map.clone();
    // println!("{map:}");
    // for (i, step) in steps.iter().enumerate() {
    //     map.broadcast(*step);
    //     println!("step {} {step:?}:\n{map:}", i + 1);
    // }
    steps.len()
}

pub fn a(input: String) -> Result<String> {
    let maps: Vec<_> = input.split("\n\n").map(parse_map).collect();
    let mut total = 1;
    for map in &maps {
        total *= solve_map(map);
    }

    Ok(total.to_string())
}

pub fn b(input: String) -> Result<String> {
    let maps: Vec<_> = input.split("\n\n").map(parse_map).collect();
    let mut total = 1;
    for map in &maps {
        total *= solve_map_b(map);
    }

    Ok(total.to_string())
}

#[test]
fn example_a() {
    let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#;
    let map = parse_map(input);
    assert_eq!(solve_map(&map), 28);
}

#[test]
fn example_b0() {
    let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#;
    let map = parse_map(input);
    assert_eq!(solve_map_b(&map), 21);
}

#[test]
fn example_b1() {
    let input = r#"#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################"#;
    let map = parse_map(input);
    assert_eq!(solve_map_b(&map), 16);
}

#[test]
fn example_b2() {
    let input = r#"#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;
    let map = parse_map(input);
    assert_eq!(solve_map_b(&map), 34);
}

#[test]
fn broadcast() {
    let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#;
    let mut map = parse_map(input);
    let instructions: Vec<_> = "RRRRDLLLLDDDDRRUURRDD"
        .chars()
        .map(Direction::from)
        .collect();
    for instruction in instructions {
        map.broadcast(instruction);
    }
    assert!(map.robots_in_shelter());
}
