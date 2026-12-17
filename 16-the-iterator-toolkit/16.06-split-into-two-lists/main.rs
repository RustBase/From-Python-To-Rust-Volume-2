// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.6 Partitioning into Two Lists
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.6.4
fn part_4() {
    let pairs = vec![("John", 72), ("Mary", 85), ("Lee", 90)];
    let (names, scores): (Vec<&str>, Vec<u8>) =
        pairs.iter().copied().unzip();
    println!("names: {names:?}");
    println!("scores: {scores:?}");
    println!("pairs kept: {}", pairs.len());
}

// Code 16.6.6
fn part_6() {
    let rows = vec![("John", 72, 'B'), ("Mary", 85, 'A')];
    let (who, marks, grades): (Vec<&str>, Vec<u8>, Vec<char>) =
        rows.into_iter().collect();
    println!("who: {who:?}");
    println!("marks: {marks:?}");
    println!("grades: {grades:?}");
}

// Code 16.6.2
fn main() {
    let scores = vec![72, 45, 90, 38, 66];
    let (passed, failed): (Vec<u8>, Vec<u8>) =
        scores.iter().copied().partition(|s| *s >= 50);
    println!("passed: {passed:?}");
    println!("failed: {failed:?}");

    part_4();
    part_6();
}
