// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.9 Sorting a Dictionary by Value
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.9.4
use std::collections::BTreeMap;

fn part_4() {
    let counts = BTreeMap::from([
        ("apple", 3), ("pear", 5), ("fig", 3), ("plum", 1), ("kiwi", 5),
    ]);
    let mut ranked: Vec<(&&str, &u32)> = counts.iter().collect();
    ranked.sort_by_key(|p| Reverse(*p.1));
    println!("top: {:?}", ranked[0]);
    println!("still: {} words", counts.len());
}

// Code 18.9.6

fn part_6() {
    let averages: HashMap<&str, f64> =
        HashMap::from([("oslo", 6.5), ("cairo", 22.25), ("lima", 19.0)]);
    let mut ranked: Vec<(&str, f64)> = averages.into_iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    println!("warmest: {ranked:?}");
}

// Code 18.9.2
use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let counts = HashMap::from([
        ("apple", 3), ("pear", 5), ("fig", 3), ("plum", 1), ("kiwi", 5),
    ]);
    let mut ranked: Vec<(&str, u32)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(word, count)| (Reverse(count), word));
    println!("ranked: {ranked:?}");

    part_4();
    part_6();
}
