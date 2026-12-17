// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.6 Counting and Grouping
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.6.4

fn part_4() {
    let pairs = [("dairy", "milk"), ("fruit", "apple"), ("dairy", "eggs"),
                 ("fruit", "pear"), ("bakery", "bread")];
    let mut groups: HashMap<&str, Vec<&str>> = HashMap::new();
    for &(aisle, item) in &pairs {
        groups.entry(aisle).or_default().push(item);
    }
    println!("dairy: {:?}", groups["dairy"]);
    let mut aisles: Vec<&str> = groups.keys().copied().collect();
    aisles.sort();
    println!("aisles: {aisles:?}");
}

// Code 18.6.2
use std::collections::HashMap;

fn main() {
    let text = "the cat and the dog and the bird";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("the: {}, cat: {}", counts["the"], counts["cat"]);
    let mut ranked: Vec<(&str, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    ranked.truncate(2);
    println!("top 2: {ranked:?}");

    part_4();
}
