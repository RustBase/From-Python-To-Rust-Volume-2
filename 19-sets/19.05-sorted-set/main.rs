// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.5 Sorted Sets
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.5.4

fn part_4() {
    let mut booked: BTreeSet<u8> = BTreeSet::from([9, 11, 14, 16]);
    if let Some(earliest) = booked.pop_first() {
        println!("canceled: {earliest}, left: {booked:?}");
    }
}

// Code 19.5.2
use std::collections::BTreeSet;

fn main() {
    let booked: BTreeSet<u8> = BTreeSet::from([14, 9, 11, 9, 16]);
    println!("hours: {booked:?}");
    println!("first: {:?}, last: {:?}", booked.first(), booked.last());
    let span: Vec<u8> = booked.range(10..15).copied().collect();
    println!("10 to 15: {span:?}");
    println!("from noon: {:?}", booked.range(12..).next());

    part_4();
}
