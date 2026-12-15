use eyre::{Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<u8> for Color {
    type Error = eyre::Report;

    fn try_from(value: u8) -> Result<Color> {
        match value {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            other => bail!("invalid color byte '{other}'"),
        }
    }
}

type BarCode = Vec<Option<Color>>;
trait BarCodeExt {
    fn from_str(text: &str) -> BarCode;
}
impl BarCodeExt for BarCode {
    fn from_str(text: &str) -> BarCode {
        BarCode::from_iter(text.as_bytes().iter().map(|char| {
            if *char == b'?' {
                None
            } else {
                Some((*char).try_into().unwrap())
            }
        }))
    }
}

fn reprint_instructions(barcode: &BarCode) -> usize {
    for repeated_length in 1..barcode.len() {
        let chunks = Vec::from_iter(barcode.chunks(repeated_length));
        let mut chunks_overlap = true;
        for color_i in 0..repeated_length {
            let mut color = None;
            let all_match = {
                let mut all_match = true;
                for chunk in &chunks {
                    let right = chunk.get(color_i).unwrap_or(&None);
                    color = match (color, right) {
                        (None, other) => *other,
                        (Some(left), None) => Some(left),
                        (Some(left), Some(right)) => {
                            if left != *right {
                                all_match = false;
                                break;
                            } else {
                                Some(left)
                            }
                        }
                    };
                }
                all_match
            };

            if !all_match {
                chunks_overlap = false;
                break;
            }
        }

        if chunks_overlap {
            return repeated_length;
        }
    }

    barcode.len()
}

pub fn a(input: String) -> Result<String> {
    let barcodes: Vec<BarCode> = input.lines().map(BarCode::from_str).collect();

    let mut instructions = 0;
    for barcode in barcodes {
        instructions += reprint_instructions(&barcode);
    }

    Ok(instructions.to_string())
}

pub fn b(input: String) -> Result<String> {
    let mut s = String::new();
    for line in input.lines() {
        s.push_str(line);
    }
    let barcode = BarCode::from_str(&s);
    Ok(reprint_instructions(&barcode).to_string())
}

#[test]
fn examples_a() -> Result<()> {
    let cases = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
        (
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
            16,
        ),
    ];

    for (case, expected_min_instructions) in cases {
        let barcode = BarCode::from_str(case);
        let min_instructions = reprint_instructions(&barcode);
        assert_eq!(
            expected_min_instructions, min_instructions,
            "for '{case}' expected {expected_min_instructions} but got {min_instructions}"
        );
    }

    Ok(())
}
