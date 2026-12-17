// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.6 Looping While Popping
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.6.4
fn part_4() {
    let mut tasks = vec!["check", "report"];

    while let Some(task) = tasks.pop() {
        println!("    doing: {task}");
        if task == "report" {
            tasks.push("send");
        }
    }
}

// Code 12.6.2
fn main() {
    let mut stack = vec![18.5, 21.0, 19.2];

    // the loop runs while pop returns Some
    while let Some(t) = stack.pop() {
        println!("    uploaded: {t:?}");
    }

    println!("left: {stack:?}");

    part_4();
}
