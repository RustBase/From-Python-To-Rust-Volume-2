// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.1 Creating a Dictionary
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.1.4

fn part_4() {
    let names = vec!["tea", "milk", "eggs"];
    let cents = vec![250, 120, 310];
    let prices: HashMap<&str, u32> =
        names.iter().copied().zip(cents.iter().copied()).collect();
    let pairs = vec![("bread", 180), ("jam", 420)];
    let shelf: HashMap<&str, u32> = pairs.into_iter().collect();
    println!("milk: {}, jam: {}", prices["milk"], shelf["jam"]);
    println!("sizes: {}, {}", prices.len(), shelf.len());
}

// Code 18.1.6

fn part_6() {
    let mut sales = HashMap::with_capacity(2);
    for (fruit, count) in [("pears", 2), ("plums", 1)] {
        sales.insert(fruit, count);
    }
    let mut items: Vec<_> = sales.into_iter().collect();
    items.sort();
    println!("sales: {items:?}");
}

// Code 18.1.2
use std::collections::HashMap;

fn main() {
    let stock = HashMap::from([("pears", 5), ("apples", 3), ("plums", 2)]);
    let empty: HashMap<&str, u32> = HashMap::new();
    let mut items: Vec<_> = stock.iter().collect();
    items.sort();
    println!("stock: {items:?}");
    println!("pears: {}, empty: {}", stock["pears"], empty.len());

    part_4();
    part_6();
}
