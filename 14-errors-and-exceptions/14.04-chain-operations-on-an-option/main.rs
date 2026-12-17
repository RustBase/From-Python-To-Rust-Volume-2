// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.4 Chaining Operations on Optional Values
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.4.4
fn plausible(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|t| (-90.0..=60.0).contains(t))
}

fn part_4() {
    for (index, text) in ["21.5", "75.0", "n/a"].into_iter().enumerate() {
        println!("    text {index}: {text} -> {:?}", plausible(text));
    }
}

// Code 14.4.6
fn part_6() {
    let names = ["north", "south"];
    let readings = [21.5];
    for (index, name) in ["north", "south", "east"].into_iter().enumerate() {
        let r = names
            .iter()
            .position(|n| *n == name)
            .and_then(|i| readings.get(i));
        println!("    name {index}: {name} -> {r:?}");
    }
}

// Code 14.4.2
fn main() {
    let days: [Vec<f64>; 2] = [vec![18.5, 21.0], vec![]];
    for (index, temps) in days.into_iter().enumerate() {
        let f = temps.last().map(|c| c * 9.0 / 5.0 + 32.0);
        println!("    day {index}: fahrenheit: {f:?}");
    }

    part_4();
    part_6();
}
