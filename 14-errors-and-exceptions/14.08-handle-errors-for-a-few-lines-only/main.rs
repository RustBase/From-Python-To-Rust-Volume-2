// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.8 Scoped Error Handling
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.8.4
fn check_reading(t: f64) -> Result<f64, String> {
    if t < -90.0 || t > 60.0 {
        return Err(format!("{t:?} C is outside the sensor range"));
    }
    Ok(t)
}

fn part_4() {
    for (index, text) in ["21.5", "75.0", "n/a"].into_iter().enumerate() {
        let r = text
            .parse::<f64>()
            .map_err(|e| e.to_string())
            .and_then(check_reading);
        match r {
            Ok(t) => println!("    text {index}: ok: {t:?}"),
            Err(e) => println!("    text {index}: rejected: {e}"),
        }
    }
}

// Code 14.8.2
use std::num::ParseFloatError;

fn report(low: &str, high: &str) {
    println!("report for {low} to {high}");
    let range = (|| -> Result<f64, ParseFloatError> {
        let lo = low.parse::<f64>()?;
        let hi = high.parse::<f64>()?;
        Ok(hi - lo)
    })();
    match range {
        Ok(r) => println!("  range: {r:?}"),
        Err(e) => println!("  range unavailable: {e}"),
    }
    println!("  report done");
}

fn main() {
    report("12.5", "21.0");
    report("12.5", "n/a");

    part_4();
}
