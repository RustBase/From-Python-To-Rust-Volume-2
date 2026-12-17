// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 11.1 Creating a List
// Prints what create_a_list.py prints, with two differences the recipe explains:
// no "shared" line (Rust has no shared rows) and two extra capacity lines (Python
// cannot reserve room). The Takeaway and Watch out claims are checked with
// assertions, which print nothing when they pass.

// Code 11.1.4
fn n_copies() {
    let days = 5;
    let visitors: Vec<u32> = vec![0; days];
    // a pattern of several values repeats with the repeat method
    let blink = [1, 0].repeat(3);
    // each row is a separate clone of the inner Vec
    let mut seats = vec![vec![0; 3]; 2];

    seats[0][1] = 1;

    println!("visitors: {visitors:?}");
    println!("blink: {blink:?}");
    println!("seats: {seats:?}");

    // Takeaway: the rows are independent
    assert_eq!(seats[1], vec![0, 0, 0]);
    // Watch out: Strings are cloned too
    let mut dashes = vec![String::from("-"); 3];
    dashes[0].push('-');
    assert_eq!(dashes, ["--", "-", "-"]);
}

// Code 11.1.6
fn reserve_room() {
    let minutes = 1440;
    let mut stamps = Vec::with_capacity(minutes);
    println!("length before: {}", stamps.len());
    println!("room for all: {}", stamps.capacity() >= minutes);

    for minute in 0..minutes {
        stamps.push(minute * 60);
    }

    println!("count: {}", stamps.len());
    println!("last: {}", stamps[minutes - 1]);

    // Takeaway: without with_capacity the pushes give the same Vec
    let mut plain = Vec::new();
    for minute in 0..minutes {
        plain.push(minute * 60);
    }
    assert_eq!(plain, stamps);
    // Watch out: with_capacity makes no elements
    let empty: Vec<i32> = Vec::with_capacity(5);
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.get(0), None);
}

// Code 11.1.2
fn main() {
    // the variable's type gives the element type of an empty Vec
    let readings: Vec<f64> = Vec::new();
    let temps = vec![18.5, 21.0, 19.2];
    let hours: Vec<u8> = (6..12).step_by(2).collect();
    let codes: Vec<char> = "NSEW".chars().collect();

    println!("readings: {readings:?}");
    println!("temps: {temps:?}");
    println!("hours: {hours:?}");
    println!("codes: {codes:?}");

    n_copies();
    reserve_room();

    // Watch out: a Vec compares equal to an array with the same values
    assert_eq!(hours, [6, 8, 10]);
    // Watch out: a signed count is converted with usize::try_from
    let n: i32 = -1;
    assert!(usize::try_from(n).is_err());
    let n: i32 = 3;
    assert_eq!(vec![0; usize::try_from(n).unwrap()], [0, 0, 0]);
}
