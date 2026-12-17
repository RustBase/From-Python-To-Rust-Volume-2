// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.5 Conditional Insertion and In Place Updates
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.5.4

fn part_4() {
    let shipments = [("bolts", 40), ("nuts", 25), ("bolts", 10)];
    let mut stock: HashMap<&str, u32> = HashMap::new();
    let mut sizes: HashMap<&str, Vec<u32>> = HashMap::new();
    for (item, qty) in shipments {
        *stock.entry(item).or_insert(0) += qty;
        sizes.entry(item).or_default().push(qty);
    }
    let mut totals: Vec<_> = stock.into_iter().collect();
    totals.sort();
    let mut lists: Vec<_> = sizes.into_iter().collect();
    lists.sort();
    println!("stock: {totals:?}");
    println!("sizes: {lists:?}");
}

// Code 18.5.6
use std::collections::hash_map::Entry;

fn part_6() {
    let mut stock: HashMap<&str, u32> =
        HashMap::from([("bolts", 50), ("nuts", 25)]);
    let orders = [("nuts", 25), ("washers", 5), ("bolts", 8)];
    for (index, (item, qty)) in orders.into_iter().enumerate() {
        match stock.entry(item) {
            Entry::Occupied(mut slot) => {
                if qty >= *slot.get() {
                    slot.remove();
                } else {
                    *slot.get_mut() -= qty;
                }
            }
            Entry::Vacant(_) => {
                println!("    order {index}: no {item} in stock");
            }
        }
    }
    let mut items: Vec<_> = stock.into_iter().collect();
    items.sort();
    println!("stock: {items:?}");
}

// Code 18.5.2
use std::collections::HashMap;

fn main() {
    let mut settings = HashMap::from([("retries", 5)]);
    let retries = *settings.entry("retries").or_insert(3);
    let timeout = *settings.entry("timeout").or_insert(30);
    println!("retries: {retries}, timeout: {timeout}");
    let mut items: Vec<_> = settings.into_iter().collect();
    items.sort();
    println!("settings: {items:?}");

    part_4();
    part_6();
}
