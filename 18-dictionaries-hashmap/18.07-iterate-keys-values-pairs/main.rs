// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.7 Iterating over a Dictionary
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.7.4

fn part_4() {
    let mut prices = HashMap::from([("tea", 3), ("milk", 2), ("eggs", 5)]);
    for price in prices.values_mut() {
        *price += 1;
    }
    for (name, price) in prices.iter_mut() {
        if *name == "tea" {
            *price = 0;
        }
    }
    let mut items: Vec<_> = prices.into_iter().collect();
    items.sort();
    println!("prices: {items:?}");
}

// Code 18.7.6

fn part_6() {
    let prices = HashMap::from([("tea", 3), ("milk", 2), ("eggs", 5)]);
    println!("items: {}", prices.len());
    println!("value: {}", prices.values().sum::<u32>());
    let priciest = prices.iter().max_by_key(|(name, price)| (**price, **name));
    println!("priciest: {priciest:?}");
}

// Code 18.7.2
use std::collections::HashMap;

fn main() {
    let stock = HashMap::from([("apples", 3), ("pears", 0), ("plums", 7)]);
    let mut pairs: Vec<(&&str, &u32)> = stock.iter().collect();
    pairs.sort();
    for (name, count) in pairs {
        println!("    {name}: {count}");
    }
    println!("total: {}", stock.values().sum::<u32>());
    for (name, count) in &stock {
        if *count == 0 {
            println!("    reorder {name}");
        }
    }

    part_4();
    part_6();
}
