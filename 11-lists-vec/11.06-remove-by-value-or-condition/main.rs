// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.6 Removing Elements by Value or Condition
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.6.4
fn part_4() {
    let mut temps = vec![18.5, -99.0, 21.0, -99.0, 19.2];

    // retain keeps the elements for which the closure returns true
    temps.retain(|&t| t != -99.0);

    println!("valid: {temps:?}");
}

// Code 11.6.6
fn part_6() {
    let winds = vec!['N', 'N', 'S', 'E', 'E', 'N'];

    // dedup drops an element equal to the one before it
    let mut changes = winds.clone();
    changes.dedup();

    // after a sort, equal elements are neighbors
    let mut directions = winds.clone();
    directions.sort();
    directions.dedup();

    println!("changes: {changes:?}");
    println!("directions: {directions:?}");
}

// Code 11.6.2
fn main() {
    let mut codes = vec!['N', 'S', 'E', 'W', 'S'];

    // find the first match, then remove it by position
    match codes.iter().position(|&c| c == 'S') {
        Some(i) => {
            codes.remove(i);
        }
        None => println!("no S to remove"),
    }

    println!("codes: {codes:?}");

    part_4();
    part_6();
}
