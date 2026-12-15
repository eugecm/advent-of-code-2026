use eyre::{ContextCompat, Result};
use std::{collections::HashMap, env, fs, sync::LazyLock};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;
mod day12;

type Solution = fn(String) -> Result<String>;

static SOLUTIONS: LazyLock<HashMap<&'static str, Solution>> = LazyLock::new(|| {
    [
        ("1a", day1::a as Solution),
        ("1b", day1::b),
        ("2a", day2::a),
        ("2b", day2::b),
        ("3a", day3::a),
        ("3b", day3::b),
        ("4a", day4::a),
        ("4b", day4::b),
        ("5a", day5::a),
        ("5b", day5::b),
        ("6a", day6::a),
        ("6b", day6::b),
        ("7a", day7::a),
        ("7b", day7::b),
        ("8a", day8::a),
        ("8b", day8::b),
        ("9a", day9::a),
        ("9b", day9::b),
        ("10a", day10::a),
        ("10b", day10::b),
        ("11a", day11::a),
        ("11b", day11::b),
        ("12a", day12::a),
    ]
    .into()
});

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();

    let solution = args.get(1).context("<day> not provided")?;
    let solution_fn = SOLUTIONS
        .get(solution.as_str())
        .context("day not implemented")?;
    let input = fs::read_to_string(args.get(2).context("<input> filename not provided")?)?
        .trim()
        .to_string();

    println!("{}", solution_fn(input)?);
    Ok(())
}
