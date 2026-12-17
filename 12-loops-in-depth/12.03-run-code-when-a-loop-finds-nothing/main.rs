// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.3 Handling a Loop That Finds Nothing
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.3.4
fn part_4() {
    let temps = vec![17.8, 19.2];

    let mut found = false;
    for &t in &temps {
        if t > 20.0 {
            found = true;
            break;
        }
    }

    println!("warm reading: {found}");
}

// Code 12.3.2
fn main() {
    let days = vec![vec![18.5, 21.0], vec![17.8, 19.2]];

    for (index, temps) in days.iter().enumerate() {
        // a labeled block: break leaves it with a value
        let warm = 'search: {
            for &t in temps {
                if t > 20.0 {
                    break 'search Some(t);
                }
            }
            None
        };
        match warm {
            Some(t) => println!("    day {index}: first warm: {t:?}"),
            None => println!("    day {index}: no warm reading"),
        }
    }

    part_4();
}
