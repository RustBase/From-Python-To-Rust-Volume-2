// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.8 Finding the Largest and Smallest Items
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.8.4

fn part_4() {
    let players = vec![
        ("John", 90), ("Mary", 72), ("Lee", 95), ("Kim", 90), ("Sara", 60),
    ];
    let mut leaders = players.clone();
    leaders.sort_by_key(|p| Reverse(p.1));
    leaders.truncate(3);
    let names: Vec<&str> = leaders.iter().map(|p| p.0).collect();
    println!("leaders: {names:?}");
}

// Code 17.8.6

fn part_6() {
    let mut scores = vec![72, 95, 60, 88, 95, 41, 77];
    scores.select_nth_unstable_by_key(2, |&s| Reverse(s));
    scores.truncate(3);
    scores.sort_by_key(|&s| Reverse(s));
    println!("best 3: {scores:?}");
}

// Code 17.8.2
use std::cmp::Reverse;

fn main() {
    let scores = vec![72, 95, 60, 88, 95, 41, 77];
    let mut ranked = scores.clone();
    ranked.sort_by_key(|&s| Reverse(s));
    let mut top = ranked.clone();
    top.truncate(3);
    println!("top 3: {top:?}");
    let mut bottom = scores.clone();
    bottom.sort();
    bottom.truncate(2);
    println!("bottom 2: {bottom:?}");
    ranked.truncate(10);
    println!("top 10: {ranked:?}");

    part_4();
    part_6();
}
