// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.5 Closures That Modify Outer Variables
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.5.4
fn for_each_warm(readings: &[f64], mut action: impl FnMut(f64)) {
    for t in readings {
        if *t > 20.0 {
            action(*t);
        }
    }
}

fn part_4() {
    let mut warm = Vec::new();
    for_each_warm(&[18.5, 21.0, 23.5], |t| warm.push(t));
    println!("warm readings: {warm:?}");
}

// Code 13.5.6
fn record_upload(uploads: &mut u32) {
    *uploads += 1;
}

fn part_6() {
    let mut uploads = 0;
    record_upload(&mut uploads);
    record_upload(&mut uploads);
    println!("uploads: {uploads}");
}

// Code 13.5.2
fn count_warm(readings: &[f64]) -> usize {
    let mut warm = 0;
    let mut tick = || warm += 1;
    for t in readings {
        if *t > 20.0 {
            tick();
        }
    }
    warm
}

fn main() {
    println!("warm readings: {}", count_warm(&[18.5, 21.0, 23.5]));

    part_4();
    part_6();
}
