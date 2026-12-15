use eyre::Result;

static PATH: &[u8; 6] = b"roygbv";

fn distance(waypoints: &[u8], src: usize, dst: u8) -> usize {
    let mut steps = 1;
    while waypoints[(src + steps) % waypoints.len()] != dst {
        steps += 1;
    }

    steps
}

pub fn a(input: String) -> Result<String> {
    let mut total_steps = 0_usize;
    for waypoint in input.as_bytes() {
        total_steps += distance(PATH, total_steps, *waypoint);
    }

    Ok(total_steps.to_string())
}

pub fn b(input: String) -> Result<String> {
    let mut char_count: [usize; 6] = [0, 0, 0, 0, 0, 0];
    for waypoint in input.as_bytes() {
        let waypoint_idx = PATH
            .iter()
            .position(|c| c == waypoint)
            .expect("waypoint exists in PATH");
        char_count[waypoint_idx] += 1;
    }

    let mut steps = 0_usize;
    let mut current_waypoint_idx = 0_usize;
    for _ in 0..input.len() {
        // The furthest away index is the first character in PATH that we have left, starting where we are, and going backwards.
        let furthest_idx = {
            let mut i = current_waypoint_idx;
            while char_count[i] == 0 {
                if i == 0 {
                    i = PATH.len() - 1;
                } else {
                    i -= 1;
                }
            }

            i
        };

        char_count[furthest_idx] -= 1;
        steps += distance(PATH, current_waypoint_idx, PATH[furthest_idx]);
        current_waypoint_idx = furthest_idx;
    }

    Ok(steps.to_string())
}

#[test]
fn examples() {
    let cases = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    for (input, expected) in cases {
        let solution = a(input.to_string());
        assert_eq!(expected.to_string(), solution.unwrap());
    }
}

#[test]
fn examples_b() {
    let cases = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    for (input, expected) in cases {
        let solution = b(input.to_string());
        assert_eq!(expected.to_string(), solution.unwrap());
    }
}
