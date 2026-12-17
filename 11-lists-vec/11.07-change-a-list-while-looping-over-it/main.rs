// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.7 Modifying a List During Iteration
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 11.7.4
fn part_4() {
    let mut temps = vec![18.5, 21.0, 19.2, 22.4];

    // collect the additions first; the loop only reads temps
    let mut follow_ups = Vec::new();
    for &t in &temps {
        if t > 20.0 {
            follow_ups.push(t - 1.0);
        }
    }
    temps.extend(follow_ups);

    println!("with follow-ups: {temps:?}");
}

// Code 11.7.2
fn main() {
    let mut temps = vec![18.5, 21.0, 19.2];

    // &mut lends each element so the loop body can change it
    for t in &mut temps {
        *t += 0.5;
    }

    println!("calibrated: {temps:?}");

    part_4();
}
