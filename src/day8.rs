use eyre::{Result, bail};
use regex::regex;

fn gen_at_least(seed: &str, min_size: usize) -> String {
    let mut generated = seed.to_string();
    let mut step = 0;
    while generated.len() < min_size {
        let suffix_len = step + 1;
        let suffix = generated[step..step + suffix_len].to_string();
        generated.extend(suffix.chars().rev());
        step += 1;
    }

    generated
}

fn skip(seed_size: usize, from: usize) -> usize {
    from * (from - 1) / 2 + seed_size + 2 * from
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut i = 0;
    while skip(seed.len(), i) < start + length {
        i += 1;
    }

    let generated = gen_at_least(seed, i + i + length);
    let previous_step: String = generated.as_str()[i - 1..i - 1 + i].chars().rev().collect();
    let this_step: String = generated.as_str()[i..i + i + 1].chars().rev().collect();
    let buffer = format!("{previous_step}{this_step}");
    let end_of_buffer_projection = skip(seed.len(), i);

    let from = buffer.len() - (end_of_buffer_projection - start) - 1;
    buffer.as_str()[from..].chars().take(length).collect()
}

pub fn a(input: String) -> Result<String> {
    let regex = regex!(r"Seed: ([a-z]+)\nPassword start: ([0-9]+)\nPassword length: ([0-9]+)");
    let Some(captures) = regex.captures(&input) else {
        bail!("invalid input");
    };
    let seed = captures.get(1).unwrap().as_str();
    let start: usize = captures.get(2).unwrap().as_str().parse()?;
    let length: usize = captures.get(3).unwrap().as_str().parse()?;
    Ok(generate_password(seed, start - 1, length))
}

pub fn b(input: String) -> Result<String> {
    let regex = regex!(r"Seed: ([a-z]+)\nPassword start: ([0-9]+)\nPassword length: ([0-9]+)");
    let Some(captures) = regex.captures(&input) else {
        bail!("invalid input");
    };
    let seed = captures.get(1).unwrap().as_str();
    let start: usize = captures.get(2).unwrap().as_str().parse()?;
    let length: usize = captures.get(3).unwrap().as_str().parse()?;
    Ok(generate_password(seed, start - 1 + 100000000000000, length))
}
