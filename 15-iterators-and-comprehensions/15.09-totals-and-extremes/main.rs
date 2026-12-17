// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.9 Totals and Extremes
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.9.4
fn part_4() {
    let temps: Vec<f64> = vec![18.5, 23.5, 21.0];
    let total: f64 = temps.iter().sum();
    println!("total: {total:?}");
    let highest = temps.iter().max_by(|a, b| a.total_cmp(b));
    println!("highest: {highest:?}");
}

// Code 15.9.6
fn part_6() {
    let readings: Vec<(&str, f64)> =
        vec![("north", 21.5), ("south", 23.0), ("east", 19.0)];
    let best = readings.iter().max_by(|a, b| a.1.total_cmp(&b.1));
    println!("warmest: {best:?}");
}

// Code 15.9.2
fn main() {
    let visitors: Vec<u32> = vec![12, 30, 7];
    let total: u32 = visitors.iter().sum();
    println!("total: {total}");
    let low = visitors.iter().min();
    let high = visitors.iter().max();
    println!("min: {low:?}, max: {high:?}");

    part_4();
    part_6();
}
