// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 12.9 Matching by Reference
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 12.9.4
fn part_4() {
    let mut title: Option<String> = Some(String::from("draft"));

    // a mutable borrow changes the String inside the Option
    if let Some(t) = &mut title {
        t.push_str(" v2");
    }

    println!("title: {title:?}");
}

// Code 12.9.6
fn part_6() {
    let names = vec![
        Some(String::from("Mary")),
        Some(String::from("John")),
        None,
    ];

    for (index, nickname) in names.iter().enumerate() {
        // as_deref turns &Option<String> into Option<&str>
        match nickname.as_deref() {
            Some("Mary") => println!("    visitor {index}: welcome back, Mary"),
            None => println!("    visitor {index}: hello, stranger"),
            Some(name) => println!("    visitor {index}: hello, {name}"),
        }
    }
}

// Code 12.9.2
fn main() {
    let nickname: Option<String> = Some(String::from("Mary"));

    // match on a reference: the pattern borrows instead of moving
    match &nickname {
        None => println!("hello, stranger"),
        Some(name) => println!("hello, {name}"),
    }

    println!("still set: {}", nickname.is_some());

    part_4();
    part_6();
}
