// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.2 Skipping and Taking Items
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.2.4
fn part_4() {
    let rows = vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"];
    let every_other: Vec<&str> =
        rows.iter().skip(1).take(6).step_by(2).copied().collect();
    println!("every other: {every_other:?}");
}

// Code 16.2.6
fn part_6() {
    let rows = vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"];
    let mut stream = rows.iter().copied();
    let header: Vec<&str> = stream.by_ref().take(2).collect();
    let body: Vec<&str> = stream.by_ref().take(3).collect();
    let rest: Vec<&str> = stream.collect();
    println!("header: {header:?}");
    println!("body: {body:?}");
    println!("rest: {rest:?}");
}

// Code 16.2.2
fn main() {
    let rows = vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"];
    let size = 3;
    for number in [2, 3, 4] {
        let start = (number - 1) * size;
        let page: Vec<&str> =
            rows.iter().skip(start).take(size).copied().collect();
        println!("    page {number}: {page:?}");
    }

    part_4();
    part_6();
}
