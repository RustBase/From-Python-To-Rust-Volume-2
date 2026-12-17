// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.4 Advanced Match Patterns
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.4.4
fn part_4() {
    let readings = [(21, "C"), (70, "F"), (5, "K")];
    for (index, (t, unit)) in readings.into_iter().enumerate() {
        match (t, unit) {
            (t, "C") if t > 20 => println!("    reading {index}: warm: {t} C"),
            (t, u @ ("C" | "F")) => {
                println!("    reading {index}: ok: {t} {u}");
            }
            (_, unit) => {
                println!("    reading {index}: unsupported unit: {unit}");
            }
        }
    }
}

// Code 12.4.2
fn describe(t: i8) -> String {
    match t {
        0 => String::from("freezing point"),
        i8::MIN..=-1 => String::from("below freezing"),
        n @ 1..=25 => format!("mild ({n})"),
        _ => String::from("hot"),
    }
}

fn main() {
    for (index, t) in [0, -3, 18, 31].into_iter().enumerate() {
        println!("    reading {index}: {t} -> {}", describe(t));
    }

    part_4();
}
