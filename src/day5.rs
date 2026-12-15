use std::collections::HashSet;

use eyre::Result;

#[derive(Debug, Clone, Copy)]
enum Button {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace { from: usize, to: usize },
    Octal,
    Backspace,
}

fn press(display: usize, button: Button) -> usize {
    let new = match button {
        Button::Digit(digit) => {
            if display == 0 {
                digit
            } else {
                display * 10 + digit
            }
        }
        Button::Multiply(digit) => display * digit,
        Button::Divide(digit) => display / digit,
        Button::Replace { from, to } => {
            // Horribly slow
            let display_s = display.to_string();
            let new_display_s = display_s.replace(&from.to_string(), &to.to_string());
            new_display_s.parse().unwrap()
        }
        Button::Octal => format!("{display:o}").parse().unwrap(),
        Button::Backspace => display / 10,
    };

    // The microwave does nothing if the press would have made the display show more than 4 digits
    if new > 9999 { display } else { new }
}

fn numbers_reachable_at_most(
    numbers: &mut HashSet<usize>,
    buttons: &[Button],
    display: usize,
    at_most: usize,
) {
    numbers.insert(display);
    if at_most == 0 {
        return;
    }

    for button in buttons {
        numbers_reachable_at_most(numbers, buttons, press(display, *button), at_most - 1);
    }
}

fn all_possible_numbers(numbers: &mut HashSet<usize>, buttons: &[Button]) {
    numbers.insert(0);
    let mut stack = vec![0];

    while let Some(display) = stack.pop() {
        for button in buttons {
            let new_display = press(display, *button);
            if !numbers.contains(&new_display) {
                numbers.insert(new_display);
                stack.push(new_display);
            }
        }
    }
}

pub fn a(_input: String) -> Result<String> {
    let buttons = [
        Button::Multiply(5),
        Button::Multiply(6),
        Button::Digit(1),
        Button::Octal,
        Button::Replace { from: 0, to: 8 },
        Button::Backspace,
        Button::Digit(7),
        Button::Divide(3),
        Button::Replace { from: 1, to: 9 },
    ];

    let mut possibilities = HashSet::new();
    numbers_reachable_at_most(&mut possibilities, &buttons, 0, 3);

    Ok(possibilities.iter().sum::<usize>().to_string())
}

pub fn b(_input: String) -> Result<String> {
    let buttons = [
        Button::Multiply(5),
        Button::Multiply(6),
        Button::Digit(1),
        Button::Octal,
        Button::Replace { from: 0, to: 8 },
        Button::Backspace,
        Button::Digit(7),
        Button::Divide(3),
        Button::Replace { from: 1, to: 9 },
    ];

    let mut possibilities = HashSet::new();
    all_possible_numbers(&mut possibilities, &buttons);

    Ok(possibilities.iter().sum::<usize>().to_string())
}

#[test]
fn test_press() {
    let cases = [
        (1, vec![Button::Digit(9), Button::Octal, Button::Backspace]),
        (
            2,
            vec![Button::Digit(9), Button::Divide(2), Button::Divide(2)],
        ),
        (4, vec![Button::Digit(9), Button::Divide(2)]),
        (5, vec![Button::Digit(9), Button::Octal, Button::Divide(2)]),
        (
            8,
            vec![Button::Digit(9), Button::Multiply(9), Button::Backspace],
        ),
        (9, vec![Button::Digit(9)]),
        (
            89,
            vec![
                Button::Digit(9),
                Button::Multiply(9),
                Button::Replace { from: 1, to: 9 },
            ],
        ),
        (
            819,
            vec![Button::Digit(9), Button::Multiply(9), Button::Digit(9)],
        ),
    ];

    for (expected, buttons) in cases {
        let mut display = 0;
        for button in buttons {
            display = press(display, button);
        }
        assert_eq!(expected, display);
    }
}
