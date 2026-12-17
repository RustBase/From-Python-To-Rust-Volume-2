// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.5 Testing and Binding in One Step
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.5.4
fn part_4() {
    let mut temps: Vec<f64> = Vec::new();

    let last = temps.pop().unwrap_or(0.0);

    println!("latest: {last:?}");
}

// Code 12.5.6
fn change(temps: &[f64]) -> Option<f64> {
    // ? returns None from change if the value is missing
    let first = temps.first()?;
    let last = temps.last()?;
    Some(last - first)
}

fn part_6() {
    println!("change: {:?}", change(&[18.5, 21.0]));
    println!("change: {:?}", change(&[]));
}

// Code 12.5.2
fn main() {
    let readings: Vec<Vec<f64>> = vec![vec![18.5, 21.0], vec![]];

    for (index, temps) in readings.iter().enumerate() {
        // if let tests for Some and binds the value in one step
        if let Some(last) = temps.last() {
            println!("    day {index}: latest: {last:?}");
        } else {
            println!("    day {index}: no reading yet");
        }
    }

    part_4();
    part_6();
}
