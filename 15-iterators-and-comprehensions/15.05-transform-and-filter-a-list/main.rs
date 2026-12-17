// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.5 Transforming and Filtering a List
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.5.4
fn to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn is_valid(c: &f64) -> bool {
    *c >= 0.0
}

fn part_4() {
    let temps: Vec<f64> = vec![18.5, -3.0, 21.0];
    let shown: Vec<f64> = temps
        .iter()
        .copied()
        .filter(is_valid)
        .map(to_fahrenheit)
        .collect();
    println!("fahrenheit: {shown:?}");
}

// Code 15.5.6
fn part_6() {
    let names = vec!["north", "", "south"];
    let labels: Vec<String> = names
        .iter()
        .filter(|n| !n.is_empty())
        .map(|n| n.to_uppercase())
        .collect();
    println!("labels: {labels:?}");
}

// Code 15.5.2
fn main() {
    let temps: Vec<f64> = vec![18.5, -3.0, 21.0];
    let shown: Vec<f64> = temps
        .iter()
        .filter(|t| **t >= 0.0)
        .map(|t| t * 9.0 / 5.0 + 32.0)
        .collect();
    println!("fahrenheit: {shown:?}");

    part_4();
    part_6();
}
