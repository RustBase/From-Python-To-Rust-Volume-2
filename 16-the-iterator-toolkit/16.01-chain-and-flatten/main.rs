// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.1 Chaining and Flattening Iterators
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.1.4
use std::iter::once;

fn part_4() {
    let morning = vec![120, 80];
    let evening = vec![45, 300, 60];
    let night = vec![15];
    let three: Vec<u32> =
        morning.iter().chain(&evening).chain(&night).copied().collect();
    println!("three: {three:?}");
    let lists = [&morning, &evening, &night];
    let flat: Vec<u32> = lists.into_iter().flatten().copied().collect();
    println!("flat: {flat:?}");
    let opening: Vec<u32> = once(0).chain(morning.iter().copied()).collect();
    println!("opening: {opening:?}");
    let mixed: Vec<u32> =
        (1..3).chain(morning.iter().copied()).chain([7]).collect();
    println!("mixed: {mixed:?}");
}

// Code 16.1.6
fn fetch_page(page: u32) -> Vec<String> {
    println!("fetching page {page}");
    ["a", "b", "c"].iter().map(|s| format!("p{page}-{s}")).collect()
}

fn part_6() {
    let first_four: Vec<String> = (1..).flat_map(fetch_page).take(4).collect();
    println!("first four: {first_four:?}");
}

// Code 16.1.2
fn main() {
    let morning = vec![120, 80];
    let evening = vec![45, 300, 60];
    let all: Vec<u32> = morning.iter().chain(&evening).copied().collect();
    println!("all: {all:?}");
    let total: u32 = morning.iter().chain(&evening).sum();
    println!("total: {total}");
    let big: Vec<u32> = morning
        .iter()
        .chain(&evening)
        .copied()
        .filter(|o| *o >= 100)
        .collect();
    println!("big: {big:?}");
    println!("morning still: {morning:?}");

    part_4();
    part_6();
}
