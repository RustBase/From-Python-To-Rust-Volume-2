// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.4 Set Operations
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.4.4

fn part_4() {
    let mut morning = HashSet::from([101, 102, 103, 104]);
    let evening = HashSet::from([103, 104, 105]);
    println!("in both: {}", morning.intersection(&evening).count());
    morning.extend(&evening);
    let mut items: Vec<_> = morning.iter().copied().collect();
    items.sort();
    println!("after |=: {items:?}");
    let keep = HashSet::from([101, 105]);
    morning.retain(|b| keep.contains(b));
    let mut items: Vec<_> = morning.into_iter().collect();
    items.sort();
    println!("after &=: {items:?}");
}

// Code 19.4.6

fn part_6() {
    let required = HashSet::from(["read", "write"]);
    let editor = HashSet::from(["read", "write", "publish"]);
    let guest = HashSet::from(["view"]);
    println!("editor has all: {}", required.is_subset(&editor));
    let strict = required.is_subset(&editor) && required != editor;
    println!("strictly more: {strict}");
    println!("guest overlaps: {}", !guest.is_disjoint(&required));
}

// Code 19.4.2
use std::collections::HashSet;

fn sorted(set: HashSet<u32>) -> Vec<u32> {
    let mut items: Vec<u32> = set.into_iter().collect();
    items.sort();
    items
}

fn main() {
    let morning = HashSet::from([101, 102, 103, 104]);
    let evening = HashSet::from([103, 104, 105]);
    println!("either: {:?}", sorted(&morning | &evening));
    println!("both: {:?}", sorted(&morning & &evening));
    println!("morning only: {:?}", sorted(&morning - &evening));
    println!("one session: {:?}", sorted(&morning ^ &evening));

    part_4();
    part_6();
}
