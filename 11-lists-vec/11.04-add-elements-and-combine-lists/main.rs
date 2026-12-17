// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.4 Adding Elements and Combining Lists
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.4.4
fn part_4() {
    let morning = vec![18.5, 21.0];
    let evening = vec![19.2, 17.8];
    let hourly = vec![vec![18.5, 18.9], vec![21.0], vec![19.2, 17.8]];

    // concat joins a list of lists into one new Vec
    let day = [morning, evening].concat();
    let flat = hourly.concat();

    println!("day: {day:?}");
    println!("flat: {flat:?}");
}

// Code 11.4.2
fn main() {
    let mut temps = vec![18.5, 21.0];
    let batch = vec![19.2, 17.8];

    temps.push(20.1);
    // extend_from_slice copies, so batch stays usable
    temps.extend_from_slice(&batch);
    temps.insert(1, 19.9);

    println!("temps: {temps:?}");
    println!("batch: {batch:?}");

    part_4();
}
