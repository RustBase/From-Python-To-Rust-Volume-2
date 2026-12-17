// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.14 Joining a List into Text
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.14.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.2];

    // join works on text, so each number becomes a String first
    let mut parts = Vec::new();
    for t in &temps {
        parts.push(format!("{t:?}"));
    }
    let text = parts.join(", ");

    println!("text: {text}");
}

// Code 11.14.2
fn main() {
    let codes = vec!["N", "S", "E", "W"];

    // join is a method of the list; the separator is its argument
    let line = codes.join(", ");
    let packed = codes.concat();

    println!("line: {line}");
    println!("packed: {packed}");

    part_4();
}
