// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.10 Copying a List and Moving Elements Out
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.10.4
fn part_4() {
    let mut names = vec![
        String::from("Mary"),
        String::from("John"),
        String::from("Ann"),
    ];

    let first = names[0].clone();
    // take moves the String out and leaves "" in its slot
    let second = std::mem::take(&mut names[1]);
    let last = names.pop();

    println!("first: {first}, second: {second}, last: {last:?}");
    println!("names: {names:?}");
}

// Code 11.10.2
fn main() {
    let mut rows = vec![vec![18.5, 21.0], vec![19.2, 17.8]];

    // clone copies every inner Vec as well
    let copy = rows.clone();
    rows[0][0] = 99.9;

    println!("copy: {copy:?}");
    println!("rows: {rows:?}");

    part_4();
}
