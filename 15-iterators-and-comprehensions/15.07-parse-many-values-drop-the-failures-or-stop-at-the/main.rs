// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.7 Parsing Many Values with Failures
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.7.4
fn part_4() {
    let days = [vec!["18.5", "21.0"], vec!["18.5", "n/a"]];
    for (index, day) in days.into_iter().enumerate() {
        let temps = day
            .iter()
            .map(|t| t.parse::<f64>())
            .collect::<Result<Vec<f64>, _>>();
        match temps {
            Ok(v) => println!("    day {index}: archived: {v:?}"),
            Err(e) => println!("    day {index}: rejected: {e}"),
        }
    }
}

// Code 15.7.2
fn main() {
    let texts = vec!["18.5", "n/a", "21.0"];
    let good: Vec<f64> = texts
        .iter()
        .filter_map(|t| t.parse::<f64>().ok())
        .collect();
    println!("display: {good:?}");

    part_4();
}
