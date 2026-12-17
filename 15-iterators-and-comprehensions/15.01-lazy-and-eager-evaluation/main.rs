// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.1 Lazy and Eager Evaluation
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.1.4
fn part_4() {
    let temps = vec![18.5, 21.0];
    let eager: Vec<f64> = temps.iter().map(|c| to_fahrenheit(*c)).collect();
    println!("list built: {eager:?}");
}

// Code 15.1.2
fn to_fahrenheit(c: f64) -> f64 {
    println!("converting {c:?}");
    c * 9.0 / 5.0 + 32.0
}

fn main() {
    let temps = vec![18.5, 21.0];
    let lazy = temps.iter().map(|c| to_fahrenheit(*c));
    println!("iterator built");
    for f in lazy {
        println!("got {f:?}");
    }

    part_4();
}
