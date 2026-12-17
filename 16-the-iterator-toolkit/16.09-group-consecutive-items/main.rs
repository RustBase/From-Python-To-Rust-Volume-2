// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.9 Grouping Consecutive Items
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.9.4
use itertools::Itertools;

fn part_4() {
    let readings =
        ["ok", "ok", "warn", "warn", "ok", "err", "err", "err", "ok"];
    let by_letter = readings.iter().chunk_by(|s| s.chars().next());
    for (letter, run) in &by_letter {
        println!("    letter {}: {}", letter.unwrap_or('?'), run.count());
    }
}

// Code 16.9.6
fn part_6() {
    let mut readings =
        ["ok", "ok", "warn", "warn", "ok", "err", "err", "err", "ok"];
    readings.sort();
    for run in readings.chunk_by(|a, b| a == b) {
        println!("    status {}: {}", run[0], run.len());
    }
}

// Code 16.9.2
fn main() {
    let readings =
        ["ok", "ok", "warn", "warn", "ok", "err", "err", "err", "ok"];
    let runs: Vec<String> = readings
        .chunk_by(|a, b| a == b)
        .map(|run| format!("{} x{}", run[0], run.len()))
        .collect();
    println!("runs: {runs:?}");

    part_4();
    part_6();
}
