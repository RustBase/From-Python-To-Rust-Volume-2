// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.11 Passing a List to a Function
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.11.4
// the function owns temps; the Vec is freed when it returns
fn archive(temps: Vec<f64>) -> usize {
    temps.len()
}

fn part_4() {
    let log = vec![19.0, 21.5, 19.7, 20.1];
    let count = archive(log);

    println!("archived: {count}");
}

// Code 11.11.2
fn average(temps: &[f64]) -> f64 {
    let mut total = 0.0;
    for t in temps {
        total += t;
    }
    total / temps.len() as f64
}

fn calibrate(temps: &mut [f64], offset: f64) {
    for t in temps {
        *t += offset;
    }
}

fn record(temps: &mut Vec<f64>, reading: f64) {
    temps.push(reading);
}

fn main() {
    let mut log = vec![18.5, 21.0, 19.2];
    calibrate(&mut log, 0.5);
    record(&mut log, 20.1);
    println!("log: {log:?}");
    println!("average: {:.1}", average(&log));

    part_4();
}
