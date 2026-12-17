// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 19.8 Two Dimensional Lists
// Prints the Outputs of the recipe's Rust snippets, in order.

// Code 19.8.4
const ROWS: usize = 3;
const COLS: usize = 4;

fn at(r: usize, c: usize) -> usize {
    assert!(r < ROWS && c < COLS, "cell ({r}, {c}) is off the grid");
    r * COLS + c
}

fn part_4() {
    let mut cells = vec![0; ROWS * COLS];
    cells[at(1, 2)] = 9;
    println!("row 1: {:?}", &cells[COLS..2 * COLS]);
    let column: Vec<i32> =
        cells.iter().skip(2).step_by(COLS).copied().collect();
    println!("column 2: {column:?}");
}

// Code 19.8.2
fn main() {
    let mut scores: Vec<Vec<u8>> = vec![vec![72, 85, 90], vec![60, 75, 88]];
    scores[1][0] = 65;
    let totals: Vec<u32> = scores
        .iter()
        .map(|row| row.iter().map(|&s| u32::from(s)).sum())
        .collect();
    let by_quiz: Vec<u32> = (0..3)
        .map(|c| scores.iter().map(|row| u32::from(row[c])).sum())
        .collect();
    let mut blank = vec![vec![0; 3]; 2];
    blank[0][0] = 1;
    println!("totals: {totals:?}, by quiz: {by_quiz:?}");
    println!("blank: {blank:?}");

    part_4();
}
