// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.1 Handling an Error
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.1.4
fn part_4() {
    for (index, text) in ["21.5", "abc"].into_iter().enumerate() {
        let t = text.parse::<f64>().unwrap_or(0.0);
        println!("    text {index}: display: {t:?}");
    }
}

// Code 14.1.6
fn part_6() {
    let mut total = 0.0;
    for text in ["21.5", "abc", "18.0"] {
        if let Ok(t) = text.parse::<f64>() {
            total += t;
        }
    }
    println!("total: {total:?}");
}

// Code 14.1.2
fn main() {
    for (index, text) in ["21.5", "abc", ""].into_iter().enumerate() {
        match text.parse::<f64>() {
            Ok(t) => println!("    text {index}: '{text}' -> {t:?} C"),
            Err(e) => println!("    text {index}: '{text}' -> {e}"),
        }
    }

    part_4();
    part_6();
}
