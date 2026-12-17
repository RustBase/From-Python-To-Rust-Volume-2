// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 13.7 Compile Time Functions
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 13.7.4
const fn round_up_pow2(n: usize) -> usize {
    let mut size = 1;
    while size < n {
        size *= 2;
    }
    size
}

const BUFFER_SIZE: usize = round_up_pow2(96);

fn part_4() {
    println!("buffer size: {BUFFER_SIZE}");
}

// Code 13.7.2
const fn per_day(minutes: usize) -> usize {
    24 * 60 / minutes
}

const READINGS_PER_DAY: usize = per_day(15);

fn main() {
    let buffer = [0.0; READINGS_PER_DAY];
    println!("readings per day: {READINGS_PER_DAY}");
    println!("buffer length: {}", buffer.len());

    part_4();
}
