// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 17.7 Priority Queues
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 17.7.4

fn part_4() {
    let mut hottest = BinaryHeap::from(vec![21, 35, 18, 29]);
    println!("hottest: {:?}", hottest.pop());
    let cities =
        [(21, "Oslo"), (35, "Cairo"), (18, "Reykjavik"), (35, "Athens")];
    let mut by_heat: BinaryHeap<_> =
        cities.into_iter().map(|(t, city)| (t, Reverse(city))).collect();
    while let Some((t, Reverse(city))) = by_heat.pop() {
        println!("    {city}: {t} C");
    }
}

// Code 17.7.2
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let tickets: [(u8, &str); 4] = [(3, "write report"), (1, "fix outage"),
                   (2, "reply to email"), (1, "restart server")];
    let mut heap = BinaryHeap::new();
    for (seq, (priority, name)) in tickets.into_iter().enumerate() {
        heap.push(Reverse((priority, seq, name)));
    }
    if let Some(Reverse((_, _, name))) = heap.peek() {
        println!("next up: {name}");
    }
    while let Some(Reverse((priority, _, name))) = heap.pop() {
        println!("    priority {priority}: {name}");
    }

    part_4();
}
