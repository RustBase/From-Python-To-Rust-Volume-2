// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.1 Looping with an Index or over Two Lists
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.1.4
fn part_4() {
    let codes = vec!['N', 'S', 'E'];
    let temps = vec![18.5, 21.0, 19.2];

    for (code, t) in codes.iter().zip(&temps) {
        println!("    station {code}: {t:?}");
    }
}

// Code 12.1.2
fn main() {
    let codes = vec!['N', 'S', 'E'];

    // enumerate counts from 0, so the report adds 1
    for (i, code) in codes.iter().enumerate() {
        println!("    station {}: {code}", i + 1);
    }

    part_4();
}
