use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use regex::regex;

use eyre::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cond {
    GreaterThan(i64),
    LessThan(i64),
}

impl Cond {
    fn eval(&self, x: i64) -> bool {
        match self {
            Cond::GreaterThan(rhs) => x > *rhs,
            Cond::LessThan(rhs) => x < *rhs,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Instruction {
    AccPlusX(i64),
    AccPlusXIf(i64, Cond),
    XMinusAcc(i64),
    XMinusAccIf(i64, Cond),
}

impl Instruction {
    fn solve(&self, output: i64) -> Vec<i64> {
        match self {
            Instruction::AccPlusX(x) => vec![output - x],
            Instruction::AccPlusXIf(x, _) => vec![output - x, output],
            Instruction::XMinusAcc(x) => vec![x - output],
            Instruction::XMinusAccIf(x, _) => vec![output - x, output],
        }
    }

    fn eval(&self, current: i64, prev: i64) -> bool {
        match self {
            Instruction::AccPlusX(x) => current == prev + x,
            Instruction::AccPlusXIf(x, cond) => {
                if cond.eval(prev) {
                    current == prev + x
                } else {
                    current == prev
                }
            }
            Instruction::XMinusAcc(x) => current == x - prev,
            Instruction::XMinusAccIf(x, cond) => {
                if cond.eval(prev) {
                    current == x - prev
                } else {
                    current == prev
                }
            }
        }
    }
}

fn apply(r: R, instruction: &Instruction) -> Vec<R> {
    match instruction {
        Instruction::AccPlusX(x) => {
            // acc = prev + x
            vec![r.add(*x)]
        }
        Instruction::AccPlusXIf(x, cond) => match cond {
            // acc = prev + x if prev > rhs
            Cond::GreaterThan(rhs) => {
                [r.keep_over(*rhs).map(|r| r.add(*x)), r.keep_under(*rhs + 1)]
                    .into_iter()
                    .flatten()
                    .collect()
            }
            Cond::LessThan(rhs) => [r.keep_under(*rhs).map(|r| r.add(*x)), r.keep_over(*rhs - 1)]
                .into_iter()
                .flatten()
                .collect(),
        },
        Instruction::XMinusAcc(x) => {
            // acc = X - prev
            vec![r.neg().add(*x)]
        }
        Instruction::XMinusAccIf(x, cond) => match cond {
            Cond::GreaterThan(rhs) => [
                r.keep_over(*rhs).map(|r| r.neg().add(*x)),
                r.keep_under(*rhs + 1),
            ]
            .into_iter()
            .flatten()
            .collect(),
            Cond::LessThan(rhs) => [
                r.keep_under(*rhs).map(|r| r.neg().add(*x)),
                r.keep_over(*rhs - 1),
            ]
            .into_iter()
            .flatten()
            .collect(),
        },
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
struct R {
    min: i64,
    max: i64,
}

impl R {
    fn new() -> Self {
        Self {
            min: i64::MIN,
            max: i64::MAX,
        }
    }

    fn add(&self, rhs: i64) -> Self {
        Self {
            min: self.min.saturating_add(rhs),
            max: self.max.saturating_add(rhs),
        }
    }

    fn neg(&self) -> Self {
        Self {
            min: self.max.saturating_neg(),
            max: self.min.saturating_neg(),
        }
    }

    fn keep_over(&self, filter: i64) -> Option<Self> {
        // I want numbers over the filter
        if filter > self.max {
            return None;
        } else if self.min > filter {
            Some(*self)
        } else {
            let min = self.min.max(filter).saturating_add(1);
            let max = self.max;
            if min <= max {
                Some(Self { max, min })
            } else {
                None
            }
        }
    }

    fn keep_under(&self, filter: i64) -> Option<Self> {
        // I want numbers under the filter
        if filter < self.min {
            return None;
        } else if filter > self.max {
            Some(*self)
        } else {
            let max = self.max.min(filter).saturating_sub(1);
            let min = self.min;
            if min <= max {
                Some(Self { min, max })
            } else {
                None
            }
        }
    }

    fn contains(&self, x: i64) -> bool {
        x >= self.min && x <= self.max
    }
}

fn solve_rec(cache: &mut HashMap<(usize, R), usize>, output: i64, prev: R, instructions: &[Instruction], i: usize) -> usize {
    if let Some(total) = cache.get(&(i, prev)) {
        return *total;
    }

    if i == instructions.len() {
        if prev.contains(output) {
            return 1;
        }
        return 0;
    }
    
    let mut total = 0;
    for next_acc in apply(prev, &instructions[i]) {
        total += solve_rec(cache, output, next_acc, instructions, i+1);
    }

    cache.insert((i, prev), total);
    total
}

fn solve(output: i64, instructions: &[Instruction]) -> usize {
    let mut cache = HashMap::new();
    solve_rec(&mut cache, output, R::new(), instructions, 0)
}

fn solve_dfs(output: i64, instructions: &[Instruction]) -> usize {
    let mut to_visit = Vec::new();
    to_visit.push((R::new(), 0));

    let mut total = 0;
    while !to_visit.is_empty() {
        let (prev, i) = to_visit.pop().unwrap();
        for next_acc in apply(prev, &instructions[i]) {
            if next_acc.min > next_acc.max {
                panic!(
                    "applying {:?} to {prev:?} got {next_acc:?}",
                    &instructions[i]
                );
            }
            if i == instructions.len() - 1 {
                if next_acc.contains(output) {
                    total += 1;
                    if total % 1_000_000_000 == 0 {
                        println!("discovered: {total}");
                    }
                }
            } else {
                to_visit.push((next_acc, i + 1));
            }
        }
    }
    total
}

//     10_000_000_000_000 low
//    100_000_000_000_000 ?
//  1_000_000_000_000_000 high

fn solve_bfs(output: i64, instructions: &[Instruction]) -> usize {
    let mut to_visit = VecDeque::new();

    to_visit.push_back(R::new());

    for (i, instruction) in instructions.iter().enumerate() {
        println!("at {i}:  there are {} instructions", to_visit.len());
        for _ in 0..to_visit.len() {
            let prev = to_visit
                .pop_front()
                .expect("popped but no more items left?");
            for next_acc in apply(prev, instruction) {
                if next_acc.min > next_acc.max {
                    panic!("applying {instruction:?} to {prev:?} got {next_acc:?}");
                }
                to_visit.push_back(next_acc);
            }
        }
    }
    // println!("ranges ({}): {to_visit:?}", to_visit.len());

    to_visit.iter().filter(|r| r.contains(output)).count()
}

fn parse(input: &str) -> Instruction {
    let acc_plus_x_re =
        regex!(r"acc = acc \+ (?<x>-?[0-9]+)( if acc (?<cond>[<>]) (?<rhs>-?[0-9]+))?");
    let x_minus_acc_re =
        regex!(r"acc = (?<x>-?[0-9]+) - acc( if acc (?<cond>[<>]) (?<rhs>-?[0-9]+))?");
    if let Some(captures) = acc_plus_x_re.captures(input) {
        let x = &captures["x"];
        if let Some(cond) = captures.name("cond") {
            let rhs = &captures["rhs"];
            let cond = if cond.as_str() == "<" {
                Cond::LessThan(rhs.parse().unwrap())
            } else {
                Cond::GreaterThan(rhs.parse().unwrap())
            };
            Instruction::AccPlusXIf(x.parse().unwrap(), cond)
        } else {
            Instruction::AccPlusX(x.parse().unwrap())
        }
    } else if let Some(captures) = x_minus_acc_re.captures(input) {
        let x = &captures["x"];
        if let Some(cond) = captures.name("cond") {
            let rhs = &captures["rhs"];
            let cond = if cond.as_str() == "<" {
                Cond::LessThan(rhs.parse().unwrap())
            } else {
                Cond::GreaterThan(rhs.parse().unwrap())
            };
            Instruction::XMinusAccIf(x.parse().unwrap(), cond)
        } else {
            Instruction::XMinusAcc(x.parse().unwrap())
        }
    } else {
        panic!("didn't match any regex. input = {input}");
    }
}

struct Computer {
    acc: i64,
}

impl Computer {
    fn new(acc: i64) -> Self {
        Self { acc }
    }

    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::AccPlusX(x) => self.acc += x,
            Instruction::AccPlusXIf(x, cond) => match cond {
                Cond::GreaterThan(rhs) => {
                    if self.acc > rhs {
                        self.acc += x;
                    }
                }
                Cond::LessThan(rhs) => {
                    if self.acc < rhs {
                        self.acc += x;
                    }
                }
            },
            Instruction::XMinusAcc(x) => self.acc = x - self.acc,
            Instruction::XMinusAccIf(x, cond) => match cond {
                Cond::GreaterThan(rhs) => {
                    if self.acc > rhs {
                        self.acc = x - self.acc;
                    }
                }
                Cond::LessThan(rhs) => {
                    if self.acc < rhs {
                        self.acc = x - self.acc;
                    }
                }
            },
        }
    }
}

pub fn b(input: String) -> Result<String> {
    let lines: Vec<_> = input.trim().lines().map(parse).collect();
    Ok(solve(2026, &lines).to_string())
}

pub fn a(input: String) -> Result<String> {
    let mut computer = Computer::new(0);
    for line in input.trim().lines() {
        let instruction = parse(line);
        computer.execute(instruction);
    }

    Ok(computer.acc.to_string())
}

#[test]
fn test_parse() {
    use Cond::*;
    use Instruction::*;

    let input = r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
"#
    .trim();
    let expected = [
        AccPlusXIf(48, LessThan(460)),
        XMinusAcc(1538),
        XMinusAccIf(2109, GreaterThan(1055)),
        AccPlusX(513),
    ];

    for (i, line) in input.lines().enumerate() {
        assert_eq!(expected[i], parse(line));
    }
}

#[test]
fn test_computer() {
    let input = r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#
    .trim();
    assert_eq!(a(input.to_string()).unwrap(), "3545".to_string());
}

#[test]
fn test_part_2() {
    let input = r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#
    .trim();
    let instructions: Vec<_> = input.trim().lines().map(parse).collect();
    let location_ids = solve(2026, &instructions);
    println!("possibilities: {location_ids:?}");
    assert_eq!(40, location_ids);
}

#[test]
fn test_part_mini() {
    let input = r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
"#
    .trim();
    let instructions: Vec<_> = input.trim().lines().map(parse).collect();
    let location_ids = solve(2026, &instructions);
    println!("possibilities: {location_ids:?}");
    assert_eq!(40, location_ids);
}

#[test]
fn test_my_instructions() {
    let input = r#"
acc = acc + 10 if acc < 0
acc = 25 - acc
acc = acc + 30
acc = acc + 10 if acc < 15
"#
    .trim();
    let instructions: Vec<_> = input.trim().lines().map(parse).collect();
    let locations = solve(30, &instructions);
    assert_eq!(40, locations);
}

#[test]
fn test_ranges() {
    let r = R::new().keep_over(10).unwrap().keep_under(15).unwrap();
    assert_eq!(R { min: 11, max: 14 }, r);
    let r = R::new()
        .keep_over(-10)
        .unwrap()
        .keep_under(1)
        .unwrap()
        .add(30);
    assert_eq!(R { min: 21, max: 30 }, r);
    let r = R::new().keep_over(-1).unwrap().keep_under(-1);
    assert!(r.is_none());
    let r = R::new().keep_over(0).unwrap().keep_under(10).unwrap().neg();
    assert_eq!(R { min: -9, max: -1 }, r);
}
