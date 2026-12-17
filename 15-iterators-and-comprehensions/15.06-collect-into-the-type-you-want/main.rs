// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 15.6 Collecting into a Chosen Type
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 15.6.4
use std::collections::{HashMap, HashSet};

fn part_4() {
    let log = vec!["north", "south", "north"];
    let stations: HashSet<&str> = log.iter().copied().collect();
    let south = stations.contains("south");
    println!("stations: {}, south: {south}", stations.len());

    let names = ["north", "south"];
    let latest: HashMap<&str, f64> =
        names.into_iter().zip([21.5, 18.0]).collect();
    println!("south: {:?}", latest.get("south"));
}

// Code 15.6.6
fn part_6() {
    let code = "N-21a";
    let digits: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    println!("digits: {digits}");
}

// Code 15.6.2
fn main() {
    let texts = vec!["18.5", "21.0", "19.5"];
    let temps: Vec<f64> = texts.iter().map(|t| t.parse().unwrap()).collect();
    println!("temps: {temps:?}");
    let count = texts
        .iter()
        .map(|t| t.parse::<f64>().unwrap())
        .collect::<Vec<_>>()
        .len();
    println!("count: {count}");

    part_4();
    part_6();
}
