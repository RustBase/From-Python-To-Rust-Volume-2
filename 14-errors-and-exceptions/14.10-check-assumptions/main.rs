// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.10 Assertions
// Prints the Outputs of the recipe's Rust snippets. Code 14.10.2 runs last,
// because it panics.

// Code 14.10.4
fn to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn part_4() {
    assert_eq!(to_fahrenheit(100.0), 212.0);
    println!("conversion checked");
}

// Code 14.10.2
fn average(temps: &[f64]) -> f64 {
    assert!(!temps.is_empty(), "average of no readings");
    let mut total = 0.0;
    for t in temps {
        total += t;
    }
    total / temps.len() as f64
}

fn main() {
    part_4();
    println!("average: {:?}", average(&[18.5, 21.0]));
    println!("average: {:?}", average(&[]));
}
