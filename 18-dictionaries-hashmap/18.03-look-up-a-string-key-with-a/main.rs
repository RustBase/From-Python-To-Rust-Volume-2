// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.3 Borrowed Lookups for Owned String Keys
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.3.4

fn part_4() {
    let mut scores: HashMap<String, i32> =
        HashMap::from([("john".to_string(), 3), ("mary".to_string(), 7)]);
    let (who, points) = "lee,12".split_once(',').unwrap_or(("", "0"));
    scores.insert(who.to_string(), points.parse().unwrap_or(0));
    *scores.entry("john".to_string()).or_insert(0) += 1;
    let mut items: Vec<_> = scores.into_iter().collect();
    items.sort();
    println!("scores: {items:?}");
}

// Code 18.3.2
use std::collections::HashMap;

fn main() {
    let scores: HashMap<String, i32> =
        HashMap::from([("john".to_string(), 3), ("mary".to_string(), 7)]);
    let name = String::from("mary");
    let (who, _) = "lee,12".split_once(',').unwrap_or(("", ""));
    println!("literal: {}", scores.get("john").copied().unwrap_or(0));
    println!("variable: {}", scores.get(&name).copied().unwrap_or(0));
    println!("piece: {}", scores.get(who).copied().unwrap_or(0));

    part_4();
}
