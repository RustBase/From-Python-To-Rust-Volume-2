// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.2 Stepping Through an Iterator Manually
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.2.4
fn part_4() {
    let text = "station,temp\nnorth,21.5\nsouth,18.0";
    let mut lines = text.lines();
    if let Some(header) = lines.next() {
        println!("columns: {header}");
    }
    for line in lines {
        println!("    data: {line}");
    }
}

// Code 15.2.2
fn main() {
    let temps = vec![18.5, 21.0, 19.5];
    let mut it = temps.iter();
    let baseline = it.next();
    println!("baseline: {baseline:?}");
    let base = *baseline.unwrap_or(&0.0);
    for t in it.by_ref() {
        println!("    change: {:?}", t - base);
    }
    println!("after the end: {:?}", it.next());

    part_4();
}
