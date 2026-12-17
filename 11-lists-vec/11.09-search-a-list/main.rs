// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.9 Searching a List
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.9.4
fn part_4() {
    let temps = vec![18.5, 21.0, 19.2, 22.4, 17.8];

    let first_warm = temps.iter().position(|&t| t > 20.0);
    let last_warm = temps.iter().rposition(|&t| t > 20.0);

    println!("first warm: {first_warm:?}");
    println!("last warm: {last_warm:?}");
}

// Code 11.9.2
fn main() {
    let codes = vec!['N', 'S', 'E', 'N', 'W'];

    // contains takes a reference to the value it looks for
    println!("has E: {}", codes.contains(&'E'));
    println!("has X: {}", codes.contains(&'X'));

    match codes.iter().position(|&c| c == 'W') {
        Some(i) => println!("index of W: {i}"),
        None => println!("no W"),
    }

    let mut count: usize = 0;
    for &c in &codes {
        if c == 'N' {
            count += 1;
        }
    }
    println!("count of N: {count}");

    part_4();
}
