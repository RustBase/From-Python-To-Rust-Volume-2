// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.7 Early Exit on a Failed Pattern
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.7.4
fn latest(temps: &[f64]) -> String {
    let Some(last) = temps.last() else {
        return String::from("no readings");
    };
    format!("latest: {last:?}")
}

fn part_4() {
    println!("{}", latest(&[18.5, 21.0]));
    println!("{}", latest(&[]));
}

// Code 12.7.2
fn main() {
    let lines = ["retries=3", "verbose", "port=8080"];

    for (index, line) in lines.into_iter().enumerate() {
        // bind on a match, leave the iteration otherwise
        let Some((key, value)) = line.split_once('=') else {
            println!("    line {index}: skipped, no '=': {line}");
            continue;
        };
        println!("    line {index}: {key} -> {value}");
    }

    part_4();
}
