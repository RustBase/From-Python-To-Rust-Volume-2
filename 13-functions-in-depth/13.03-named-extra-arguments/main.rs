// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.3 Named Extra Arguments
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.3.4
fn unit_of(labels: &[(&str, &str)]) -> String {
    for (k, v) in labels {
        if *k == "unit" {
            return v.to_string();
        }
    }
    String::from("C")
}

fn part_4() {
    println!("unit: {}", unit_of(&[("station", "north"), ("unit", "F")]));
    println!("unit: {}", unit_of(&[("station", "north")]));
}

// Code 13.3.2
fn tag(reading: f64, labels: &[(&str, &str)]) -> String {
    let mut parts = Vec::new();
    for (k, v) in labels {
        parts.push(format!("{k}={v}"));
    }
    format!("{reading:?} [{}]", parts.join(", "))
}

fn main() {
    println!("labeled: {}", tag(21.0, &[("station", "north"), ("unit", "C")]));
    println!("unlabeled: {}", tag(18.5, &[]));

    part_4();
}
