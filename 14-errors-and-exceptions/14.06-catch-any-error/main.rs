// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.6 Catching Any Error
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.6.2
use std::error::Error;

fn load(line: &str) -> Result<(String, u8, f64), Box<dyn Error>> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 3 {
        return Err(format!("expected 3 fields, got {}", parts.len()).into());
    }
    let count = parts[1].parse::<u8>()?;
    let temp = parts[2].parse::<f64>()?;
    Ok((parts[0].to_string(), count, temp))
}

fn main() {
    let lines = ["north,3,21.5", "south,x,18.0", "east,2,n/a", "west"];
    for (index, line) in lines.into_iter().enumerate() {
        match load(line) {
            Ok((name, count, temp)) => {
                println!("    row {index}: {name}: {count} sensors, {temp:?} C")
            }
            Err(e) => println!("    row {index}: skipped '{line}': {e}"),
        }
    }
}
