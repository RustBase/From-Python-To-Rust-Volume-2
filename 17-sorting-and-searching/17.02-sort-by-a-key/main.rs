// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.2 Sorting by a Key
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.2.4
fn part_4() {
    let mut files = vec!["notes.txt", "photo.png", "data.csv"];
    files.sort_by_cached_key(|f| {
        f.rsplit('.').next().unwrap_or("").to_string()
    });
    println!("by type: {files:?}");
}

// Code 17.2.6
fn part_6() {
    let mut names = vec!["bob", "Alice", "carol", "Dave"];
    names.sort();
    println!("plain: {names:?}");
    names.sort_by_cached_key(|n| n.to_lowercase());
    println!("ignoring case: {names:?}");
}

// Code 17.2.2
fn main() {
    let mut files = vec![
        (String::from("notes.txt"), 12),
        (String::from("photo.png"), 340),
        (String::from("data.csv"), 57),
    ];
    files.sort_by_key(|f| f.1);
    let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
    println!("by size: {names:?}");
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
    println!("by name: {names:?}");

    part_4();
    part_6();
}
