// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.11 Dictionary Comprehensions and Inversion
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.11.4
use std::collections::BTreeMap;

fn part_4() {
    let prices = HashMap::from([("tea", 300), ("cake", 450), ("soup", 700)]);
    let discounted: BTreeMap<&str, u32> =
        prices.iter().map(|(item, p)| (*item, p - 50)).collect();
    println!("discounted: {discounted:?}");
}

// Code 18.11.6

fn part_6() {
    let codes: HashMap<&str, u16> =
        HashMap::from([("US", 1), ("CA", 1), ("FR", 33)]);
    let by_code: HashMap<u16, &str> =
        codes.iter().map(|(country, code)| (*code, *country)).collect();
    println!("code 33: {}, entries: {}", by_code[&33], by_code.len());
    let mut groups: HashMap<u16, Vec<&str>> = HashMap::new();
    for (country, code) in &codes {
        groups.entry(*code).or_default().push(*country);
    }
    let mut ones = groups[&1].clone();
    ones.sort();
    println!("code 1: {ones:?}");
}

// Code 18.11.2
use std::collections::HashMap;

fn main() {
    let names = vec!["john", "mary", "lee"];
    let lengths: HashMap<&str, usize> =
        names.iter().map(|n| (*n, n.len())).collect();
    let long_names: HashMap<&str, usize> = names
        .iter()
        .filter(|n| n.len() > 3)
        .map(|n| (*n, n.len()))
        .collect();
    let mut items: Vec<_> = lengths.into_iter().collect();
    items.sort();
    println!("lengths: {items:?}");
    let mut long: Vec<&str> = long_names.into_keys().collect();
    long.sort();
    println!("long: {long:?}");

    part_4();
    part_6();
}
