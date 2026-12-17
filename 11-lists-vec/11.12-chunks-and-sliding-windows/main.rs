// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.12 Chunks and Sliding Windows
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.12.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0];

    let batches = temps.chunks_exact(3);
    let left_over = batches.remainder();
    for batch in batches {
        println!("    full batch: {batch:?}");
    }
    println!("left over: {left_over:?}");
}

// Code 11.12.6
fn part_6() {
    let temps = vec![18.5, 21.0, 19.2, 17.8];

    for pair in temps.windows(2) {
        println!("    change: {:+.1}", pair[1] - pair[0]);
    }
}

// Code 11.12.2
fn main() {
    let temps = vec![18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0];

    // chunks yields slices of up to 3; the last may be shorter
    for batch in temps.chunks(3) {
        println!("    batch: {batch:?}");
    }

    part_4();
    part_6();
}
