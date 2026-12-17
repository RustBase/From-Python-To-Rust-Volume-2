// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.13 Nested Dictionaries
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.13.4

fn part_4() {
    let mut grades = HashMap::from([
        ("John", HashMap::from([("math", 90), ("art", 75)])),
        ("Mary", HashMap::from([("math", 60)])),
    ]);
    if let Some(mary) = grades.get_mut("Mary") {
        mary.insert("art", 82);
    }
    grades.entry("Lee").or_default().insert("art", 70);
    println!("John math: {}", grades["John"]["math"]);
    println!("Mary art: {}", grades["Mary"]["art"]);
    let lee_math = grades.get("Lee").and_then(|m| m.get("math"));
    println!("Lee math: {lee_math:?}");
}

// Code 18.13.2
use std::collections::HashMap;

fn main() {
    let mut rosters =
        HashMap::from([("math", vec!["John", "Mary"]), ("art", vec!["Lee"])]);
    if let Some(math) = rosters.get_mut("math") {
        math.push("Kim");
    }
    rosters.entry("music").or_default().push("Sara");
    println!("math: {}", rosters["math"].join(", "));
    let mut classes: Vec<&str> = rosters.keys().copied().collect();
    classes.sort();
    println!("classes: {classes:?}");

    part_4();
}
