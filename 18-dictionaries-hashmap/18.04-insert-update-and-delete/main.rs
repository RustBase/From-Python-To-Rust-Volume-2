// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.4 Modifying Entries
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.4.4

fn part_4() {
    let mut scores = HashMap::from([("john", 15), ("mary", 9)]);
    scores.extend([("kim", 1), ("mary", 6)]);
    let mut items: Vec<_> = scores.into_iter().collect();
    items.sort();
    println!("scores: {items:?}");
}

// Code 18.4.6

fn part_6() {
    let mut scores =
        HashMap::from([("john", 15), ("mary", 6), ("lee", 4), ("kim", 0)]);
    if let Some(removed) = scores.remove("lee") {
        println!("removed lee: {removed}");
    }
    let ghost = scores.remove("ghost").unwrap_or(0);
    println!("ghost: {ghost}");
    scores.retain(|_, s| *s > 0);
    let mut items: Vec<_> = scores.into_iter().collect();
    items.sort();
    println!("scores: {items:?}");
}

// Code 18.4.2
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::from([("john", 10), ("mary", 7)]);
    scores.insert("lee", 4);
    if let Some(old) = scores.insert("mary", 9) {
        println!("mary was {old}");
    }
    if let Some(score) = scores.get_mut("john") {
        *score += 5;
    }
    let mut items: Vec<_> = scores.into_iter().collect();
    items.sort();
    println!("scores: {items:?}");

    part_4();
    part_6();
}
