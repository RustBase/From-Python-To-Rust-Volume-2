// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.2 Modifying and Querying a Set
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.2.4

fn part_4() {
    let mut online = HashSet::from(["john"]);
    for (index, name) in ["lee", "john"].into_iter().enumerate() {
        if online.insert(name) {
            println!("    name {index}: {name} joined");
        } else {
            println!("    name {index}: {name} was already online");
        }
    }
    println!("zed removed: {}", online.remove("zed"));
}

// Code 19.2.6

fn part_6() {
    let blocked = HashSet::from(["spam_bot", "troll42"]);
    let names = ["john", "troll42", "mary"];
    let allowed: Vec<&str> =
        names.into_iter().filter(|n| !blocked.contains(n)).collect();
    println!("allowed: {allowed:?}");
    let open_rooms = HashSet::from([101, 204]);
    println!("204 open: {}", open_rooms.contains(&204));
}

// Code 19.2.2
use std::collections::HashSet;

fn main() {
    let mut online = HashSet::from(["john", "mary"]);
    online.insert("lee");
    online.remove("mary");
    online.remove("zed");
    online.extend(["kim", "sara"]);
    let mut names: Vec<&str> = online.iter().copied().collect();
    names.sort();
    println!("online: {names:?}");
    let lee_in = online.contains("lee");
    println!("lee in: {lee_in}, mary out: {}", !online.contains("mary"));

    part_4();
    part_6();
}
