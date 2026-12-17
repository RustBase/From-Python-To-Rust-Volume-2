// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.3 Modifying Elements During Iteration
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.3.4
fn part_4() {
    let mut temps = vec![18.5, 21.0, 19.5];
    let corrections = vec![0.5, -1.0, 0.0];
    for (t, c) in temps.iter_mut().zip(&corrections) {
        *t += c;
    }
    println!("corrected: {temps:?}");
}

// Code 15.3.2
fn main() {
    let mut temps = vec![18.5, 21.0, 19.5];
    for t in temps.iter_mut() {
        *t += 0.5;
    }
    println!("calibrated: {temps:?}");

    part_4();
}
