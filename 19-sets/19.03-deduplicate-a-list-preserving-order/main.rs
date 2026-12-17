// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.3 Removing Duplicates While Preserving Order
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.3.4

fn part_4() {
    let signups =
        ["john@x.io", "mary@x.io", "JOHN@x.io", "john@x.io", "lee@x.io"];
    let mut seen = HashSet::new();
    let by_person: Vec<&str> = signups
        .into_iter()
        .filter(|e| seen.insert(e.to_lowercase()))
        .collect();
    println!("by person: {by_person:?}");
}

// Code 19.3.2
use std::collections::HashSet;

fn main() {
    let signups =
        ["john@x.io", "mary@x.io", "JOHN@x.io", "john@x.io", "lee@x.io"];
    let mut seen = HashSet::new();
    let unique: Vec<&str> =
        signups.into_iter().filter(|e| seen.insert(*e)).collect();
    println!("unique: {unique:?}");

    part_4();
}
