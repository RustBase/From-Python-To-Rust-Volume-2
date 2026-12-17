# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.8 Two Dimensional Lists

# Code 19.8.1
scores = [[72, 85, 90], [60, 75, 88]]
scores[1][0] = 65
totals = [sum(row) for row in scores]
by_quiz = [sum(row[c] for row in scores) for c in range(3)]
blank = [[0] * 3 for _ in range(2)]
blank[0][0] = 1
print(f"totals: {totals}, by quiz: {by_quiz}")
print(f"blank: {blank}")

# Code 19.8.3
rows, cols = 3, 4
cells = [0] * (rows * cols)

def at(r, c):
    return r * cols + c

cells[at(1, 2)] = 9
print(f"row 1: {cells[1 * cols:2 * cols]}")
print(f"column 2: {cells[2::cols]}")
