// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.6 Binary Search
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.6.4
fn part_4() {
    let mut prices = vec![10, 20, 20, 30, 50];
    let first = prices.partition_point(|&p| p < 20);
    let end = prices.partition_point(|&p| p <= 20);
    println!("range of 20s: {first}..{end}");
    let at = prices.partition_point(|&p| p <= 25);
    prices.insert(at, 25);
    println!("after insert: {prices:?}");
}

// Code 17.6.6
fn part_6() {
    let timestamps = vec![3, 7, 7, 12, 20];
    println!("ascending: {}", timestamps.is_sorted());
    println!("strictly: {}", timestamps.is_sorted_by(|a, b| a < b));
    let files = vec![("a.log", 120), ("b.log", 300), ("c.log", 250)];
    println!("by size: {}", files.is_sorted_by_key(|f| f.1));
}

// Code 17.6.2
fn main() {
    let prices = vec![10, 20, 20, 30, 50];
    for (index, x) in [30, 25].into_iter().enumerate() {
        match prices.binary_search(&x) {
            Ok(i) => println!("    search {index}: {x} found at {i}"),
            Err(i) => {
                println!("    search {index}: {x} not found, goes at {i}");
            }
        }
    }

    part_4();
    part_6();
}
