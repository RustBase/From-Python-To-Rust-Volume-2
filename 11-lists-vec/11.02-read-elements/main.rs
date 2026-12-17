// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.2 Reading Elements
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.2.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.2, 17.8];

    for i in [2, 10] {
        match temps.get(i) {
            Some(t) => println!("    reading {i}: {t}"),
            None => println!("    reading {i}: not taken"),
        }
    }
}

// Code 11.2.6
fn part_6() {
    let days: Vec<Vec<f64>> = vec![vec![18.5, 21.0, 19.2], vec![]];

    for temps in &days {
        let first = temps.first();
        let last = temps.last();
        println!("    first: {first:?}, last: {last:?}");
    }
}

// Code 11.2.2
fn main() {
    let temps = vec![18.5, 21.0, 19.2, 17.8];
    let n = temps.len();

    println!("count: {n}");
    println!("first: {}", temps[0]);
    println!("third: {}", temps[2]);
    println!("last: {}", temps[n - 1]);
    println!("second to last: {}", temps[n - 2]);

    part_4();
    part_6();
}
