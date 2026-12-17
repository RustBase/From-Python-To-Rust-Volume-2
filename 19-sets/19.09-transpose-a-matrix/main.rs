// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.9 Transposing a Matrix
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.9.4
fn part_4() {
    let mut square = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
    let n = square.len();
    for r in 0..n {
        for c in r + 1..n {
            let (above, below) = (square[r][c], square[c][r]);
            square[r][c] = below;
            square[c][r] = above;
        }
    }
    println!("square: {square:?}");
}

// Code 19.9.2
fn main() {
    let sales = vec![vec![10, 20, 30], vec![40, 50, 60]];
    let cols = sales.first().map_or(0, |row| row.len());
    let by_quarter: Vec<Vec<u32>> = (0..cols)
        .map(|c| sales.iter().map(|row| row[c]).collect())
        .collect();
    println!("by quarter: {by_quarter:?}");

    part_4();
}
