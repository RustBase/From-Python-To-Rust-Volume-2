// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.4 Iterating by Value
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.4.4
fn part_4() {
    let names: Vec<String> = vec![
        String::from("north"),
        String::from("south"),
        String::from("northeast"),
    ];
    let northern: Vec<String> = names
        .iter()
        .filter(|n| n.starts_with('n'))
        .cloned()
        .collect();
    println!("northern: {northern:?}");
    println!("all: {names:?}");
}

// Code 15.4.6
fn part_6() {
    let pending: Vec<String> =
        vec![String::from("north"), String::from("south")];
    // into_iter moves each String out of pending
    let labels: Vec<String> = pending
        .into_iter()
        .map(|mut name| {
            name.push_str("-station");
            name
        })
        .collect();
    println!("labels: {labels:?}");
}

// Code 15.4.2
fn main() {
    let temps: Vec<f64> = vec![18.5, 21.0, 23.5];
    let warm: Vec<f64> = temps
        .iter()
        .filter(|t| **t > 20.0)
        .copied()
        .collect();
    println!("warm: {warm:?}");
    println!("all: {temps:?}");

    part_4();
    part_6();
}
