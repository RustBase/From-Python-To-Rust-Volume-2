// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.13 Splitting Text into a List
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.13.4
fn part_4() {
    let setting = "path=/data=archive";

    // splitn counts pieces: 2 pieces means 1 cut
    let first_cut: Vec<&str> = setting.splitn(2, '=').collect();
    // rsplitn works from the end and yields the last piece first
    let last_cut: Vec<&str> = setting.rsplitn(2, '=').collect();

    println!("first cut: {first_cut:?}");
    println!("last cut: {last_cut:?}");
}

// Code 11.13.6
fn part_6() {
    let report = "18.5\n21.0\r\n19.2\n";

    let rows: Vec<&str> = report.lines().collect();

    println!("rows: {rows:?}");
}

// Code 11.13.2
fn main() {
    let line = "  18.5  21.0 19.2 ";
    let record = "N,S,,E";

    let readings: Vec<&str> = line.split_whitespace().collect();
    let codes: Vec<&str> = record.split(',').collect();

    println!("readings: {readings:?}");
    println!("codes: {codes:?}");

    part_4();
    part_6();
}
