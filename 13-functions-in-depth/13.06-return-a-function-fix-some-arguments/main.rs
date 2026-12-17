// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.6 Returning Functions and Partial Application
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.6.4
fn scale(t: f64, factor: f64, offset: f64) -> f64 {
    t * factor + offset
}

fn part_4() {
    let to_fahrenheit = |t| scale(t, 1.8, 32.0);
    println!("fahrenheit: {:.1}", to_fahrenheit(21.0));
}

// Code 13.6.2
fn make_converter(offset: f64) -> impl Fn(f64) -> f64 {
    move |t| t + offset
}

fn main() {
    let north = make_converter(0.5);
    let south = make_converter(-0.3);
    println!("north: {:?}", north(21.0));
    println!("south: {:?}", south(21.0));

    part_4();
}
