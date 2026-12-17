// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.12 Stopping Iteration Early
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.12.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.5, 22.0];
    let first = temps.iter().find(|&&t| t > 20.0);
    let place = temps.iter().position(|&t| t > 20.0);
    println!("first above 20: {first:?} at {place:?}");
}

// Code 15.12.6
fn part_6() {
    let log = vec![18.5, 21.0, -999.0, 19.5];
    let valid: Vec<f64> = log
        .iter()
        .take_while(|&&t| t != -999.0)
        .copied()
        .collect();
    println!("before the outage: {valid:?}");
}

// Code 15.12.2
fn main() {
    let temps = vec![18.5, 21.0, 19.5, 22.0];
    let hot = temps.iter().any(|&t| t > 30.0);
    let valid = temps.iter().all(|&t| t > 0.0);
    println!("any above 30: {hot}");
    println!("all above 0: {valid}");

    part_4();
    part_6();
}
