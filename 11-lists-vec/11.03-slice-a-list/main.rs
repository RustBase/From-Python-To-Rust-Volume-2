// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.3 Slicing a List
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.3.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0];

    let mut every_other = Vec::new();
    for i in (0..temps.len()).step_by(2) {
        every_other.push(temps[i]);
    }

    println!("every other: {every_other:?}");
}

// Code 11.3.6
fn part_6() {
    let mut temps = vec![18.5, 21.0, 19.2, 17.8, 20.1];

    // the same count: copy the new values over the run
    temps[1..3].copy_from_slice(&[20.0, 20.5]);
    println!("corrected: {temps:?}");

    // another count: splice replaces the run and resizes the Vec
    temps.splice(1..3, [20.25]);
    println!("averaged: {temps:?}");
}

// Code 11.3.2
fn main() {
    let temps = vec![18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0];

    // a slice borrows a run of the Vec; it copies nothing
    let weekdays = &temps[0..5];
    let weekend = &temps[5..];
    let first_three = &temps[..3];

    println!("weekdays: {weekdays:?}");
    println!("weekend: {weekend:?}");
    println!("first three: {first_three:?}");

    part_4();
    part_6();
}
