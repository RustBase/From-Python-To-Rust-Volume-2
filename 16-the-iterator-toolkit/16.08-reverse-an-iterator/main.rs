// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.8 Reversing an Iterator
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.8.4
use std::iter::successors;

fn part_4() {
    let doublings =
        successors(Some(1), |x| if *x < 16 { Some(x * 2) } else { None });
    let mut largest_first: Vec<i32> = doublings.collect();
    largest_first.reverse();
    println!("largest first: {largest_first:?}");
}

// Code 16.8.6
fn part_6() {
    for (index, word) in ["stressed", "日本"].into_iter().enumerate() {
        let back: String = word.chars().rev().collect();
        println!("    word {index}: {word} -> {back}");
    }
}

// Code 16.8.2
fn main() {
    let readings = vec![12, 7, 30, 18, 5];
    let newest_first: Vec<i32> = readings
        .iter()
        .copied()
        .filter(|r| *r >= 10)
        .rev()
        .collect();
    println!("newest first: {newest_first:?}");

    part_4();
    part_6();
}
