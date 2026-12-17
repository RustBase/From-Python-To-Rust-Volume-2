// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.8 Nested Comprehensions and Cartesian Pairs
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.8.4
fn part_4() {
    let stations = vec!["north", "south"];
    let hours: Vec<u8> = vec![6, 12];
    let plan: Vec<(&str, u8)> = stations
        .iter()
        .flat_map(|s| hours.iter().map(move |h| (*s, *h)))
        .collect();
    println!("plan: {plan:?}");
}

// Code 15.8.6
fn part_6() {
    let mut plan = Vec::new();
    for s in ["north", "south"] {
        for h in [6_u8, 12] {
            plan.push((s, h));
        }
    }
    println!("plan: {plan:?}");
}

// Code 15.8.2
fn main() {
    let days = vec![vec![18.5, 21.0], vec![19.5], vec![20.0, 22.5]];
    let week: Vec<f64> = days.iter().flatten().copied().collect();
    println!("week: {week:?}");

    part_4();
    part_6();
}
