// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.3 Propagating Errors
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.3.4
fn first_reading(temps: &[f64]) -> Result<f64, String> {
    let t = temps.first().ok_or(String::from("no readings yet"))?;
    Ok(*t)
}

fn part_4() {
    for (index, temps) in [vec![18.5, 21.0], vec![]].into_iter().enumerate() {
        match first_reading(&temps) {
            Ok(t) => println!("    day {index}: first: {t:?}"),
            Err(e) => println!("    day {index}: error: {e}"),
        }
    }
}

// Code 14.3.6
fn part_6() {
    let good: Option<f64> = "21.5".parse::<f64>().ok();
    let bad: Option<f64> = "n/a".parse::<f64>().ok();
    println!("display: {good:?}");
    println!("display: {bad:?}");
}

// Code 14.3.2
use std::num::ParseFloatError;

fn parse_reading(text: &str) -> Result<f64, ParseFloatError> {
    let t = text.parse::<f64>()?;
    Ok(t)
}

fn daily_range(low: &str, high: &str) -> Result<f64, ParseFloatError> {
    Ok(parse_reading(high)? - parse_reading(low)?)
}

fn main() {
    let pairs = [("12.5", "21.0"), ("12.5", "n/a")];
    for (index, (low, high)) in pairs.into_iter().enumerate() {
        match daily_range(low, high) {
            Ok(r) => println!("    pair {index}: range: {r:?}"),
            Err(e) => println!("    pair {index}: error: {e}"),
        }
    }

    part_4();
    part_6();
}
