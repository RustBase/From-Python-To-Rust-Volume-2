// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.4 Stable and Unstable Sorting
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.4.4
use std::cmp::Reverse;

fn part_4() {
    let mut orders =
        vec![("west", 1), ("east", 2), ("west", 3), ("east", 4), ("north", 5)];
    orders.sort_by_key(|o| Reverse(o.1));
    orders.sort_by_key(|o| o.0);
    println!("newest first: {orders:?}");
}

// Code 17.4.6
fn part_6() {
    let mut orders =
        vec![("west", 1), ("east", 2), ("west", 3), ("east", 4), ("north", 5)];
    orders.sort_unstable_by_key(|o| (o.0, o.1));
    println!("by region and id: {orders:?}");
    let mut counts = vec![5, 2, 9, 2, 7];
    counts.sort_unstable();
    println!("counts: {counts:?}");
}

// Code 17.4.2
fn main() {
    let mut orders =
        vec![("west", 1), ("east", 2), ("west", 3), ("east", 4), ("north", 5)];
    orders.sort_by_key(|o| o.0);
    println!("by region: {orders:?}");

    part_4();
    part_6();
}
