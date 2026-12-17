// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.11 Iterator Performance
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.11.4
use std::mem::size_of_val;

fn part_4() {
    let readings = vec![3, 4, 5, 6];
    let plain = readings.iter();
    let chain = readings.iter().filter(|r| **r % 2 == 0).map(|r| r * r);
    println!("slice iterator: {} bytes", size_of_val(&plain));
    println!("filter and map: {} bytes", size_of_val(&chain));
}

// Code 16.11.2
fn main() {
    let readings = vec![3, 4, 5, 6];
    let chain_total: i32 =
        readings.iter().filter(|r| **r % 2 == 0).map(|r| r * r).sum();
    let mut loop_total = 0;
    for r in &readings {
        if *r % 2 == 0 {
            loop_total += r * r;
        }
    }
    println!("chain: {chain_total}, loop: {loop_total}");

    part_4();
}
