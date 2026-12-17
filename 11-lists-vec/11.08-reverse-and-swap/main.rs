// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.8 Reversing and Swapping
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.8.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.2];

    for t in temps.iter().rev() {
        println!("    reading: {t:?}");
    }
}

// Code 11.8.6
fn part_6() {
    let mut temps = vec![18.5, 21.0, 19.2, 17.8];

    temps.swap(1, 2);

    println!("swapped: {temps:?}");
}

// Code 11.8.2
fn main() {
    let mut temps = vec![18.5, 21.0, 19.2, 17.8];

    // a reversed copy: clone the Vec, then reverse the clone
    let mut newest_first = temps.clone();
    newest_first.reverse();
    temps.reverse();

    println!("newest first: {newest_first:?}");
    println!("reversed in place: {temps:?}");

    part_4();
    part_6();
}
