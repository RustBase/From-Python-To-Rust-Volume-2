// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.12 Valid Key Types
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.12.4

fn to_cents(price: f64) -> i64 {
    (price * 100.0).round() as i64
}

fn part_4() {
    let prices = [19.99, 5.5, 19.99, 7.25];
    let mut sales: HashMap<i64, u32> = HashMap::new();
    for price in prices {
        *sales.entry(to_cents(price)).or_insert(0) += 1;
    }
    println!("sold at 19.99: {}", sales[&to_cents(19.99)]);
    println!("same cents: {}", to_cents(0.1 + 0.2) == to_cents(0.3));
}

// Code 18.12.6

fn part_6() {
    let mut sales: HashMap<u64, u32> = HashMap::new();
    for price in [19.99_f64, 5.5, 19.99] {
        *sales.entry(price.to_bits()).or_insert(0) += 1;
    }
    let mut keys: Vec<f64> = sales.keys().map(|b| f64::from_bits(*b)).collect();
    keys.sort_by(f64::total_cmp);
    let count = sales[&19.99_f64.to_bits()];
    println!("keys: {keys:?}, sold at 19.99: {count}");
}

// Code 18.12.2
use std::collections::HashMap;

fn main() {
    let seats =
        HashMap::from([((1, 1), "John"), ((1, 2), "Mary"), ((2, 1), "Lee")]);
    println!("seat (1, 2): {}", seats[&(1, 2)]);
    println!("seat (9, 9): {}", seats.get(&(9, 9)).unwrap_or(&"empty"));
    let mut chart: Vec<_> = seats.into_iter().collect();
    chart.sort();
    println!("chart: {chart:?}");

    part_4();
    part_6();
}
