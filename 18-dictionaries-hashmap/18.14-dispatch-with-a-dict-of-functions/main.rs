// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.14 Dispatch Tables
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.14.4
fn apply(name: &str, a: i32, b: i32) -> Option<i32> {
    match name {
        "add" => Some(a + b),
        "sub" => Some(a - b),
        "mul" => Some(a * b),
        _ => None,
    }
}

fn part_4() {
    for (index, name) in ["sub", "pow"].into_iter().enumerate() {
        println!("    command {index}: {name} -> {:?}", apply(name, 6, 3));
    }
}

// Code 18.14.6
fn part_6() {
    let steps: [fn(i32) -> i32; 3] = [|x| x * 2, |x| x + 5, i32::abs];
    let mut value = -4;
    for (index, step) in steps.into_iter().enumerate() {
        value = step(value);
        println!("    step {index}: value {value}");
    }
}

// Code 18.14.2
use std::collections::HashMap;

fn add(a: i32, b: i32) -> i32 { a + b }
fn sub(a: i32, b: i32) -> i32 { a - b }
fn mul(a: i32, b: i32) -> i32 { a * b }

fn main() {
    let ops: HashMap<&str, fn(i32, i32) -> i32> = HashMap::from([
        ("add", add as fn(i32, i32) -> i32), ("sub", sub), ("mul", mul),
    ]);
    let commands = [("add", 6, 3), ("mul", 6, 3), ("pow", 2, 3)];
    for (index, (name, a, b)) in commands.into_iter().enumerate() {
        match ops.get(name) {
            Some(op) => println!("    command {index}: {name} -> {}", op(a, b)),
            None => println!("    command {index}: {name} -> unknown command"),
        }
    }

    part_4();
    part_6();
}
