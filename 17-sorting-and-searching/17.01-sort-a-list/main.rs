// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.1 Sorting a List
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.1.4
fn part_4() {
    let scores = vec![72, 90, 85, 61];
    let mut passed: Vec<u8> =
        scores.iter().copied().filter(|s| *s >= 70).collect();
    passed.sort();
    println!("passed: {passed:?}");
}

// Code 17.1.6
use std::cmp::Reverse;

fn part_6() {
    let mut scores = vec![72, 90, 85, 61];
    scores.sort_by(|a, b| b.cmp(a));
    println!("scores: {scores:?}");
    let mut players = vec![("John", 90), ("Mary", 72), ("Lee", 90)];
    players.sort_by_key(|p| Reverse(p.1));
    println!("players: {players:?}");
}

// Code 17.1.2
fn main() {
    let mut scores = vec![72, 90, 85, 61];
    let mut ranked = scores.clone();
    ranked.sort();
    println!("ranked: {ranked:?}");
    println!("register: {scores:?}");
    scores.sort();
    println!("sorted in place: {scores:?}");

    part_4();
    part_6();
}
