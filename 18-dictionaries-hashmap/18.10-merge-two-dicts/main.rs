// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.10 Merging Two Dictionaries
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.10.4

fn part_4() {
    let mut counted = HashMap::from([("apples", 3), ("pears", 5)]);
    let recount = HashMap::from([("pears", 2), ("plums", 7)]);
    counted.extend(recount);
    let mut items: Vec<_> = counted.into_iter().collect();
    items.sort();
    println!("counted: {items:?}");
}

// Code 18.10.6

fn part_6() {
    let counted = HashMap::from([("apples", 3), ("pears", 5)]);
    let recount = HashMap::from([("pears", 2), ("plums", 7)]);
    let mut added = counted.clone();
    for (name, n) in &recount {
        *added.entry(*name).or_insert(0) += n;
    }
    let mut items: Vec<_> = added.into_iter().collect();
    items.sort();
    println!("added: {items:?}");
}

// Code 18.10.2
use std::collections::HashMap;

fn main() {
    let counted = HashMap::from([("apples", 3), ("pears", 5)]);
    let recount = HashMap::from([("pears", 2), ("plums", 7)]);
    let mut latest = counted.clone();
    latest.extend(&recount);
    let mut items: Vec<_> = latest.into_iter().collect();
    items.sort();
    println!("latest: {items:?}");
    let mut kept: Vec<_> = counted.into_iter().collect();
    kept.sort();
    println!("counted kept: {kept:?}");

    part_4();
    part_6();
}
