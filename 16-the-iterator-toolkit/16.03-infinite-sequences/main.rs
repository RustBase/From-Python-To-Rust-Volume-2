// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.3 Infinite Sequences
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.3.4
use std::iter::successors;

fn part_4() {
    let every_15: Vec<i32> = (0..).step_by(15).take(4).collect();
    println!("every 15: {every_15:?}");
    let down: Vec<i32> =
        successors(Some(10), |x| Some(x - 1)).take(3).collect();
    println!("down: {down:?}");
    let halves: Vec<f64> =
        successors(Some(0.0), |x| Some(x + 0.5)).take(4).collect();
    println!("halves: {halves:?}");
}

// Code 16.3.6
use std::iter::{repeat, repeat_n};

fn part_6() {
    let line: String = repeat("-").take(3).collect();
    println!("line: {line}");
    let zeros: Vec<i32> = repeat_n(0, 3).collect();
    println!("zeros: {zeros:?}");
}

// Code 16.3.2
fn main() {
    let tickets = ["login bug", "typo", "crash", "slow page", "refund"];
    let agents = ["John", "Mary"];
    let numbered = (1001..).zip(tickets);
    for ((number, ticket), agent) in numbered.zip(agents.iter().cycle()) {
        println!("    #{number} {ticket} -> {agent}");
    }

    part_4();
    part_6();
}
