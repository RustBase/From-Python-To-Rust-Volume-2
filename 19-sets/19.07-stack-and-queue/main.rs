// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.7 Stacks and Queues
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.7.4
use std::collections::VecDeque;

fn part_4() {
    let mut queue = VecDeque::from([("report", 2), ("photo", 4)]);
    queue.push_back(("label", 3));
    println!("next: {:?}", queue.front());
    while let Some((name, pages)) = queue.pop_front() {
        println!("    printing {name} ({pages} pages)");
    }
}

// Code 19.7.6

fn part_6() {
    let mut recent = VecDeque::with_capacity(3);
    for job in [101, 103, 104, 105] {
        if recent.len() == 3 {
            recent.pop_front();
        }
        recent.push_back(job);
    }
    println!("recent: {recent:?}");
    recent.pop_back();
    recent.push_front(100);
    recent.rotate_right(1);
    println!("rotated: {recent:?}");
}

// Code 19.7.2
fn balanced(text: &str) -> bool {
    let mut stack = Vec::new();
    for ch in text.chars() {
        match ch {
            '(' | '[' => stack.push(ch),
            ')' if stack.pop() != Some('(') => return false,
            ']' if stack.pop() != Some('[') => return false,
            _ => {}
        }
    }
    stack.is_empty()
}

fn main() {
    for (index, text) in ["(a[b])", "(a]", "(("].into_iter().enumerate() {
        println!("    text {index}: {text} -> {}", balanced(text));
    }

    part_4();
    part_6();
}
