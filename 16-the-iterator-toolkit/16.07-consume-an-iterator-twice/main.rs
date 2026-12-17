// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.7 Consuming an Iterator Twice
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.7.4
fn part_4() {
    let readings = vec![12, 7, 30, 18, 5];
    let big = readings.iter().copied().filter(|r| *r >= 10);
    let total: i32 = big.clone().sum();
    let count = big.count();
    println!("total: {total}, count: {count}");
}

// Code 16.7.6
fn big_ones(readings: &[i32]) -> impl Iterator<Item = i32> {
    readings.iter().copied().filter(|r| *r >= 10)
}

fn part_6() {
    let readings = vec![12, 7, 30, 18, 5];
    let total: i32 = big_ones(&readings).sum();
    println!("total: {total}");
    println!("count: {}", big_ones(&readings).count());
    let (total, count) =
        big_ones(&readings).fold((0, 0), |(t, c), r| (t + r, c + 1));
    println!("one pass: {total}, {count}");
}

// Code 16.7.2
fn main() {
    let readings = vec![12, 7, 30, 18, 5];
    let mut big = readings.iter().copied().filter(|r| *r >= 10);
    let first: i32 = big.by_ref().sum();
    println!("first pass: {first}");
    let second: i32 = big.sum();
    println!("second pass: {second}");
    let kept: Vec<i32> =
        readings.iter().copied().filter(|r| *r >= 10).collect();
    let total: i32 = kept.iter().sum();
    println!("total: {total}, count: {}", kept.len());

    part_4();
    part_6();
}
