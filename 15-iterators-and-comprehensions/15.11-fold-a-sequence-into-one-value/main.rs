// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.11 Folding a Sequence into One Value
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.11.4
fn part_4() {
    for (index, rain) in [vec![1.5, 2.5], vec![]].into_iter().enumerate() {
        let total = rain.iter().copied().reduce(|a, b| a + b);
        println!("    day {index}: rain: {total:?}");
    }
}

// Code 15.11.2
fn main() {
    let temps = vec![18.5, 21.0, 19.5];
    let (count, total) = temps
        .iter()
        .fold((0, 0.0), |(n, s), t| (n + 1, s + t));
    println!("count: {count}, average: {:?}", total / count as f64);

    part_4();
}
