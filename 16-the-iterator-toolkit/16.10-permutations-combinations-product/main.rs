// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 16.10 Combinatoric Iterators
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 16.10.4

fn part_4() {
    let names = vec!["John", "Mary", "Lee", "Kim"];
    for [a, b] in names[..3].iter().array_combinations::<2>() {
        println!("    {a} works with {b}");
    }
}

// Code 16.10.6
use itertools::iproduct;
use std::iter::repeat_n;

fn part_6() {
    let sizes = vec!["S", "M"];
    let colors = vec!["red", "blue", "green"];
    let variants: Vec<String> = iproduct!(sizes.iter(), colors.iter())
        .map(|(s, c)| format!("{s}-{c}"))
        .collect();
    println!("variants: {variants:?}");
    let bits: Vec<String> = repeat_n([0, 1].iter(), 3)
        .multi_cartesian_product()
        .map(|b| b.iter().join(""))
        .collect();
    println!("bits: {bits:?}");
}

// Code 16.10.2
use itertools::Itertools;

fn main() {
    let names = vec!["John", "Mary", "Lee", "Kim"];
    let podiums: Vec<String> = names[..3]
        .iter()
        .permutations(2)
        .map(|p| p.iter().join("-"))
        .collect();
    let pairs: Vec<String> = names
        .iter()
        .combinations(2)
        .map(|c| c.iter().join("-"))
        .collect();
    println!("podiums: {podiums:?}");
    println!("pairs: {pairs:?}");
    let perm = names.iter().permutations(2).count();
    let comb = names.iter().combinations(2).count();
    println!("counts: {perm}, {comb}");

    part_4();
    part_6();
}
