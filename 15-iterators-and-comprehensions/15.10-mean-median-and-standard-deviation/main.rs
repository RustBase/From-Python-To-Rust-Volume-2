// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.10 Descriptive Statistics
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.10.4
fn stdev(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let m = xs.iter().sum::<f64>() / n;
    let sq: f64 = xs.iter().map(|x| (x - m) * (x - m)).sum();
    (sq / (n - 1.0)).sqrt()
}

fn part_4() {
    let temps = vec![18.5, 21.0, 19.5, 22.0, 20.0];
    println!("stdev: {:.2}", stdev(&temps));
}

// Code 15.10.2
fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn median(xs: &[f64]) -> f64 {
    let mut s = xs.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let mid = s.len() / 2;
    if s.len() % 2 == 0 { (s[mid - 1] + s[mid]) / 2.0 } else { s[mid] }
}

fn main() {
    let temps = vec![18.5, 21.0, 19.5, 22.0, 20.0];
    println!("mean: {:?}", mean(&temps));
    println!("median: {:?}", median(&temps));
    println!("median of four: {:?}", median(&temps[..4]));

    part_4();
}
