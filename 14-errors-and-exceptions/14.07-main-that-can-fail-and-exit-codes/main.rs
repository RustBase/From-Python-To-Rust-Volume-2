// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.7 Fallible Main Functions and Exit Codes
// Prints the Outputs of the recipe's Rust snippets. Code 14.7.2 runs last,
// because it ends with exit code 2.

// Code 14.7.4

fn part_4() -> Result<(), Box<dyn Error>> {
    let t = "21.5".parse::<f64>()?;
    println!("reading: {t:?}");
    Ok(())
}

// Code 14.7.2
use std::error::Error;
use std::process::ExitCode;

fn run(text: &str) -> Result<(), Box<dyn Error>> {
    let t = text.parse::<f64>()?;
    println!("reading: {t:?}");
    Ok(())
}

fn main() -> ExitCode {
    part_4().expect("21.5 is a number");
    match run("n/a") {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
