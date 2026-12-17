// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.5 Removing Elements by Position
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.5.4
fn part_4() {
    let mut log = vec![18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0];

    // drain removes a run and hands the removed elements back
    let removed: Vec<f64> = log.drain(1..3).collect();
    // split_off cuts off the tail as a new Vec
    let tail = log.split_off(3);

    println!("removed: {removed:?}");
    println!("tail: {tail:?}");
    println!("log: {log:?}");
}

// Code 11.5.6
fn part_6() {
    let mut log = vec![18.5, 21.0, 19.2, 17.8];
    let mut recent = vec![20.1, 22.4, 23.0];

    log.truncate(2);
    recent.clear();

    println!("log: {log:?}");
    println!("recent: {recent:?}");
}

// Code 11.5.2
fn main() {
    let mut log = vec![18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0];

    // pop returns an Option: None when the Vec is empty
    let last = log.pop();
    let second = log.remove(1);
    log.remove(0);

    println!("last: {last:?}");
    println!("second: {second:?}");
    println!("log: {log:?}");

    part_4();
    part_6();
}
