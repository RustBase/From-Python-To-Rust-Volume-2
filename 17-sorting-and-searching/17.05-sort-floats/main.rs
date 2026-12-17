// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.5 Sorting Floats
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.5.4
fn part_4() {
    let mut valid = vec![21.5, f64::NAN, 19.75, 22.0];
    valid.retain(|r| !r.is_nan());
    valid.sort_by(f64::total_cmp);
    println!("valid: {valid:?}");
    let mut rooms: Vec<(&str, f64)> =
        vec![("hall", 18.5), ("kitchen", 22.0), ("study", 20.25)];
    rooms.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("warmest first: {rooms:?}");
}

// Code 17.5.2
fn main() {
    let mut in_order = vec![21.5, f64::NAN, 19.75, 22.0];
    in_order.sort_by(f64::total_cmp);
    println!("in order: {in_order:?}");

    part_4();
}
