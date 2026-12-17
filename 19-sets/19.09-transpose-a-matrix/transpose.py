# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.9 Transposing a Matrix

# Code 19.9.1
sales = [[10, 20, 30], [40, 50, 60]]
by_quarter = [list(column) for column in zip(*sales)]
print(f"by quarter: {by_quarter}")

# Code 19.9.3
square = [[1, 2, 3], [4, 5, 6], [7, 8, 9]]
n = len(square)
for r in range(n):
    for c in range(r + 1, n):
        square[r][c], square[c][r] = square[c][r], square[r][c]
print(f"square: {square}")
