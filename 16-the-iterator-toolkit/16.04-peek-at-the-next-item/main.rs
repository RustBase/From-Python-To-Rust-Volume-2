// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.4 Peeking at the Next Item
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.4.4
fn part_4() {
    let mut readings = [7, 9, 4].into_iter().peekable();
    if let Some(first) = readings.peek() {
        println!("starts with {first}");
    }
    let all: Vec<i32> = readings.collect();
    println!("all: {all:?}");
}

// Code 16.4.2
fn main() {
    let mut chars = "12+345-6".chars().peekable();
    let mut tokens = Vec::new();
    while let Some(c) = chars.next() {
        let mut token = c.to_string();
        if c.is_ascii_digit() {
            while let Some(d) = chars.next_if(char::is_ascii_digit) {
                token.push(d);
            }
        }
        tokens.push(token);
    }
    println!("tokens: {tokens:?}");

    part_4();
}
