// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.2 Iterating over a String
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.2.4
fn part_4() {
    let label = "Ab東京";

    // the offset is in bytes: 東 takes three
    for (i, ch) in label.char_indices() {
        println!("    offset {i}: {ch}");
    }
}

// Code 12.2.6
fn part_6() {
    let label = "Ab東";

    for b in label.bytes() {
        println!("    byte: {b}");
    }
}

// Code 12.2.8
fn part_8() {
    let label = "Ab東";

    let mirror: String = label.chars().rev().collect();

    println!("mirror: {mirror}");
}

// Code 12.2.2
fn main() {
    let label = "Ab東";

    for ch in label.chars() {
        println!("    char: {ch}");
    }

    part_4();
    part_6();
    part_8();
}
