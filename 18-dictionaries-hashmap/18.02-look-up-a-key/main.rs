// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 18.2 Looking Up a Key
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 18.2.4

fn part_4() {
    let settings = HashMap::from([("theme", "dark"), ("lang", "en")]);
    for (index, name) in ["theme", "font"].into_iter().enumerate() {
        let found = settings.contains_key(name);
        println!("    setting {index}: {name} set: {found}");
    }
    if let Some(theme) = settings.get("theme") {
        println!("theme is {theme}");
    }
}

// Code 18.2.6

fn part_6() {
    let discounts = HashMap::from([("gold", 20), ("silver", 10)]);
    for (index, tier) in ["gold", "bronze"].into_iter().enumerate() {
        let percent = discounts.get(tier).copied().unwrap_or(0);
        println!("    tier {index}: {tier} -> {percent}");
    }
    let nicknames = HashMap::from([("john", String::from("Johnny"))]);
    for (index, person) in ["john", "mary"].into_iter().enumerate() {
        let shown = nicknames.get(person).map(String::as_str).unwrap_or(person);
        println!("    person {index}: hello, {shown}");
    }
}

// Code 18.2.2
use std::collections::HashMap;

fn main() {
    let ports: HashMap<&str, u16> =
        HashMap::from([("http", 80), ("https", 443)]);
    println!("http port: {}", ports["http"]);
    for (index, service) in ["https", "ftp"].into_iter().enumerate() {
        match ports.get(service) {
            Some(port) => println!("    service {index}: {service} -> {port}"),
            None => {
                println!("    service {index}: {service} -> not configured");
            }
        }
    }

    part_4();
    part_6();
}
