// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 14.5 Converting an Error During Propagation
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 14.5.4
fn sensor_id(text: &str) -> Result<u32, String> {
    text.parse::<u32>()
        .map_err(|_| String::from("sensor id must be a whole number"))
}

fn part_4() {
    for (index, text) in ["7", "7.5"].into_iter().enumerate() {
        match sensor_id(text) {
            Ok(id) => println!("    text {index}: sensor: {id}"),
            Err(e) => println!("    text {index}: error: {e}"),
        }
    }
}

// Code 14.5.2
fn parse_line(line: &str) -> Result<(String, f64), String> {
    let (name, text) = line
        .split_once(',')
        .ok_or_else(|| format!("no comma in '{line}'"))?;
    let t = text
        .parse::<f64>()
        .map_err(|e| format!("bad reading '{text}': {e}"))?;
    Ok((name.to_string(), t))
}

fn main() {
    let lines = ["north,21.5", "south,n/a", "east"];
    for (index, line) in lines.into_iter().enumerate() {
        match parse_line(line) {
            Ok((name, t)) => println!("    line {index}: {name} -> {t:?}"),
            Err(e) => println!("    line {index}: error: {e}"),
        }
    }

    part_4();
}
