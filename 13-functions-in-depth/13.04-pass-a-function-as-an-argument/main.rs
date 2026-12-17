// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.4 Passing a Function as an Argument
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.4.4
fn to_kelvin(c: f64) -> f64 {
    c + 273.15
}

fn part_4() {
    let units: [(&str, fn(f64) -> f64); 2] =
        [("F", to_fahrenheit), ("K", to_kelvin)];
    for (index, (name, f)) in units.into_iter().enumerate() {
        println!("    unit {index}: 21.0 C in {name}: {:.2}", f(21.0));
    }
}

// Code 13.4.2
fn to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn convert_all(readings: &[f64], f: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut result = Vec::new();
    for r in readings {
        result.push(f(*r));
    }
    result
}

fn main() {
    let readings = vec![18.5, 21.0];
    let offset = 0.5;
    println!("fahrenheit: {:?}", convert_all(&readings, to_fahrenheit));
    println!("calibrated: {:?}", convert_all(&readings, |r| r + offset));

    part_4();
}
