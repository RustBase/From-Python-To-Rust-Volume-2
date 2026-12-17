// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.5 Running Totals
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.5.4
use std::iter::once;

fn part_4() {
    let balances = vec![100, 70, 120, 30, 50];
    let lowest: Vec<i32> = balances
        .iter()
        .scan(i32::MAX, |low, b| {
            *low = (*low).min(*b);
            Some(*low)
        })
        .collect();
    println!("lowest: {lowest:?}");
    let changes = vec![100, -30, 50, -90, 20];
    let running = changes.iter().scan(0, |t, c| {
        *t += c;
        Some(*t)
    });
    let with_start: Vec<i32> = once(0).chain(running).collect();
    println!("with start: {with_start:?}");
}

// Code 16.5.6
fn part_6() {
    let changes = vec![100, -30, 50, -90, 20];
    let alert: Vec<i32> = changes
        .iter()
        .scan(0, |total, change| {
            *total += change;
            if *total < 50 { None } else { Some(*total) }
        })
        .collect();
    println!("until below 50: {alert:?}");
}

// Code 16.5.2
fn main() {
    let changes = vec![100, -30, 50, -90, 20];
    let balances: Vec<i32> = changes
        .iter()
        .scan(0, |total, change| {
            *total += change;
            Some(*total)
        })
        .collect();
    println!("balances: {balances:?}");

    part_4();
    part_6();
}
