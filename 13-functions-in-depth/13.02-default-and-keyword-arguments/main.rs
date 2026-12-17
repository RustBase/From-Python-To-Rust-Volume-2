// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.2 Default and Keyword Arguments
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.2.4
fn fmt_temp(t: f64, unit: &str, digits: usize) -> String {
    format!("{t:.digits$} {unit}")
}

// the common call, with the usual unit and precision fixed
fn fmt_celsius(t: f64) -> String {
    fmt_temp(t, "C", 1)
}

fn part_4() {
    println!("default unit: {}", fmt_celsius(21.0));
    println!("unit given: {}", fmt_temp(69.8, "F", 1));
}

// Code 13.2.2
fn connect(host: &str, port: Option<u16>, retries: Option<u8>) -> String {
    let port = port.unwrap_or(5432);
    let retries = retries.unwrap_or(3);
    format!("{host}:{port} (retries {retries})")
}

fn main() {
    println!("defaults: {}", connect("north", None, None));
    println!("port given: {}", connect("north", Some(6543), None));
    println!("retries given: {}", connect("north", None, Some(5)));

    part_4();
}
