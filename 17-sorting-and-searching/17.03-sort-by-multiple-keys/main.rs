// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.3 Sorting by Multiple Keys
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.3.4
fn part_4() {
    let mut staff = vec![
        ("John", "sales", 52), ("Mary", "ops", 61), ("Lee", "sales", 47),
        ("Kim", "ops", 70), ("Sara", "sales", 52),
    ];
    staff.sort_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)));
    let names: Vec<&str> = staff.iter().map(|p| p.0).collect();
    println!("names down: {names:?}");
}

// Code 17.3.2
use std::cmp::Reverse;

fn main() {
    let mut staff = vec![
        ("John", "sales", 52), ("Mary", "ops", 61), ("Lee", "sales", 47),
        ("Kim", "ops", 70), ("Sara", "sales", 52),
    ];
    staff.sort_by_key(|p| (p.1, p.2));
    let names: Vec<&str> = staff.iter().map(|p| p.0).collect();
    println!("pay up: {names:?}");
    staff.sort_by_key(|p| (p.1, Reverse(p.2)));
    let names: Vec<&str> = staff.iter().map(|p| p.0).collect();
    println!("pay down: {names:?}");

    part_4();
}
