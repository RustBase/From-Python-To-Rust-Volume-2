// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.9 Deliberate Panics
// Prints the Outputs of the recipe's Rust snippets. Code 14.9.2 runs last,
// because it panics.

// Code 14.9.4
fn part_4() {
    let interval: u16 = "15".parse().unwrap();
    println!("every {interval} minutes");
}

// Code 14.9.6
fn export_csv() -> String {
    todo!("CSV export")
}

fn part_6() {
    let ready = false;
    if ready {
        println!("{}", export_csv());
    }
    println!("export not ready yet");
}

// Code 14.9.2
fn main() {
    part_4();
    part_6();
    let interval: u16 = "15m"
        .parse()
        .expect("interval must be a whole number of minutes");
    println!("every {interval} minutes");
}
