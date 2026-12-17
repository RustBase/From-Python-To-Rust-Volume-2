// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.8 Functions That Never Return
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.8.2
use std::process;

fn fail(message: &str) -> ! {
    eprintln!("error: {message}");
    process::exit(2)
}

fn station_name(names: &[&str], i: usize) -> String {
    let Some(name) = names.get(i) else {
        fail(&format!("no station {i}"));
    };
    name.to_string()
}

fn main() {
    let names = ["north", "south"];
    println!("station: {}", station_name(&names, 1));
    println!("station: {}", station_name(&names, 5));
}
