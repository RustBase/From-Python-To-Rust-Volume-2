// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.6 Immutable Sets
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.6.4
use std::collections::HashSet;

fn part_4() {
    let mut combos: HashSet<BTreeSet<&str>> = HashSet::new();
    for picked in [vec!["ham", "cheese"], vec!["cheese", "ham"], vec!["veg"]] {
        combos.insert(picked.into_iter().collect());
    }
    println!("distinct combos: {}", combos.len());
}

// Code 19.6.2
use std::collections::{BTreeSet, HashMap};

fn main() {
    let toppings = BTreeSet::from(["ham", "cheese", "veg"]);
    let menu = HashMap::from([
        (BTreeSet::from(["ham", "cheese"]), 9),
        (BTreeSet::from(["veg"]), 7),
    ]);
    let order = BTreeSet::from(["cheese", "ham"]);
    println!("price: {}", menu[&order]);
    println!("toppings: {toppings:?}");

    part_4();
}
