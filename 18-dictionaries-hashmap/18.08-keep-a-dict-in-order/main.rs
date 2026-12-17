// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.8 Ordered Dictionaries
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.8.4
use std::collections::BTreeMap;

fn part_4() {
    let prices =
        BTreeMap::from([("pear", 4), ("apple", 3), ("mango", 9), ("fig", 6)]);
    for (name, price) in &prices {
        println!("    {name}: {price}");
    }
    let early: Vec<&str> = prices.range("a".."g").map(|(n, _)| *n).collect();
    println!("early: {early:?}");
    let first = prices.first_key_value().map(|(n, _)| *n);
    let last = prices.last_key_value().map(|(n, _)| *n);
    println!("first: {}, last: {}", first.unwrap_or(""), last.unwrap_or(""));
}

// Code 18.8.6

fn part_6() {
    let mut cache = IndexMap::from([("home", 1), ("docs", 1), ("blog", 1)]);
    if let Some((index, _, visits)) = cache.get_full_mut("home") {
        *visits += 1;
        let last = cache.len() - 1;
        cache.move_index(index, last);
    }
    let oldest = cache.shift_remove_index(0);
    println!("evicted: {oldest:?}");
    let items: Vec<(&str, u32)> = cache.into_iter().collect();
    println!("cache: {items:?}");
}

// Code 18.8.2
use indexmap::IndexMap;

fn main() {
    let mut settings = IndexMap::from([("host", "localhost"),
        ("port", "8080"), ("debug", "off"), ("name", "demo")]);
    settings.insert("port", "9090");
    settings.shift_remove("debug");
    settings.insert("debug", "on");
    let keys: Vec<&str> = settings.keys().copied().collect();
    println!("keys: {keys:?}");
    println!("second: {:?}", settings.get_index(1));

    part_4();
    part_6();
}
