// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.8 Unpacking a List into Variables
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.8.4
fn describe(temps: &[f64]) -> String {
    match temps {
        [] => String::from("no readings"),
        [only] => format!("one reading: {only:?}"),
        [first, .., last] => format!("from {first:?} to {last:?}"),
    }
}

fn part_4() {
    let days = vec![vec![18.5, 21.0, 19.2], vec![17.8], vec![]];
    for (index, day) in days.iter().enumerate() {
        println!("    day {index}: {}", describe(day));
    }
}

// Code 12.8.2
fn main() {
    let temps = vec![18.5, 21.0, 19.2, 17.8];

    // .. stands for the elements in between; rest binds them
    let [first, second, rest @ ..] = temps.as_slice() else {
        println!("fewer than two readings");
        return;
    };

    println!("first: {first:?}, second: {second:?}");
    println!("rest: {rest:?}");

    part_4();
}
