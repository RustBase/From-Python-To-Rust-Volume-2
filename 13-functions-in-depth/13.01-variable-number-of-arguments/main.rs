// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.1 Variable Numbers of Arguments
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.1.4
fn log(level: &str, messages: &[&str]) {
    for m in messages {
        println!("[{level}] {m}");
    }
}

fn part_4() {
    log("INFO", &["sensor online", "uplink ok"]);
    log("WARN", &["battery low"]);
}

// Code 13.1.2
fn total(counts: &[u32]) -> u32 {
    let mut result = 0;
    for c in counts {
        result += c;
    }
    result
}

fn main() {
    println!("two days: {}", total(&[12, 30]));
    println!("three days: {}", total(&[12, 30, 7]));
    let week = vec![5, 8, 13];
    println!("from a list: {}", total(&week));

    part_4();
}
