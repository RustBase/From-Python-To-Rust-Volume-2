// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.2 Raising an Error
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.2.4
fn station_name(name: &str) -> Result<String, String> {
    if name.is_empty() {
        Err(String::from("station name is empty"))
    } else if name.chars().count() > 12 {
        Err(format!("station name '{name}' is too long"))
    } else {
        Ok(name.to_lowercase())
    }
}

fn part_4() {
    let names = ["North", "", "Northern Highlands"];
    for (index, name) in names.into_iter().enumerate() {
        match station_name(name) {
            Ok(n) => println!("    name {index}: stored: {n}"),
            Err(e) => println!("    name {index}: rejected: {e}"),
        }
    }
}

// Code 14.2.2
fn check_reading(t: f64) -> Result<f64, String> {
    if t < -90.0 || t > 60.0 {
        return Err(format!("{t:?} C is outside the sensor range"));
    }
    Ok(t)
}

fn main() {
    for (index, t) in [21.5, 75.0].into_iter().enumerate() {
        match check_reading(t) {
            Ok(t) => println!("    reading {index}: ok: {t:?}"),
            Err(e) => println!("    reading {index}: rejected: {e}"),
        }
    }

    part_4();
}
