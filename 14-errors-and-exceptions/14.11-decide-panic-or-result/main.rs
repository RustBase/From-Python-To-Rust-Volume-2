// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.11 Choosing Between Panics and Results
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.11.2
fn parse_hour(text: &str) -> Result<u8, String> {
    let hour = text.parse::<u8>().map_err(|e| e.to_string())?;
    if hour > 23 {
        return Err(format!("hour {hour} is not on the clock"));
    }
    Ok(hour)
}

fn slot(hour: u8) -> usize {
    assert!(hour <= 23, "bug: slot({hour})");
    usize::from(hour) * 4
}

fn main() {
    for (index, text) in ["6", "25", "six"].into_iter().enumerate() {
        match parse_hour(text) {
            Ok(hour) => println!("    text {index}: slot: {}", slot(hour)),
            Err(e) => println!("    text {index}: bad input: {e}"),
        }
    }
}
