# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.7 Consuming an Iterator Twice

# Code 16.7.1
readings = [12, 7, 30, 18, 5]
big = (r for r in readings if r >= 10)
print(f"first pass: {sum(big)}")
print(f"second pass: {sum(big)}")
kept = [r for r in readings if r >= 10]
print(f"total: {sum(kept)}, count: {len(kept)}")

# Code 16.7.3
from itertools import tee

readings = [12, 7, 30, 18, 5]
first, second = tee(r for r in readings if r >= 10)
total = sum(first)
count = sum(1 for _ in second)
print(f"total: {total}, count: {count}")

# Code 16.7.5
def big_ones(readings):
    return (r for r in readings if r >= 10)

readings = [12, 7, 30, 18, 5]
print(f"total: {sum(big_ones(readings))}")
print(f"count: {sum(1 for _ in big_ones(readings))}")
total, count = 0, 0
for r in big_ones(readings):
    total, count = total + r, count + 1
print(f"one pass: {total}, {count}")
