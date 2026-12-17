// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.1 Creating a Set
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.1.4

fn part_4() {
    let raw = ["Rust", "python ", "RUST", "Go", " python"];
    let unique: HashSet<String> =
        raw.iter().map(|t| t.trim().to_lowercase()).collect();
    let short: HashSet<&str> =
        unique.iter().map(String::as_str).filter(|t| t.len() < 5).collect();
    let mut all: Vec<&str> = unique.iter().map(String::as_str).collect();
    all.sort();
    let mut few: Vec<&str> = short.into_iter().collect();
    few.sort();
    println!("unique: {all:?}");
    println!("short: {few:?}");
}

// Code 19.1.2
use std::collections::HashSet;

fn main() {
    let tags = HashSet::from(["rust", "python", "web", "rust"]);
    let same: HashSet<&str> =
        ["web", "rust", "python", "web"].into_iter().collect();
    let empty: HashSet<&str> = HashSet::new();
    let mut sorted: Vec<&str> = tags.iter().copied().collect();
    sorted.sort();
    println!("tags: {sorted:?}");
    println!("equal: {}, empty: {}", tags == same, empty.len());

    part_4();
}
