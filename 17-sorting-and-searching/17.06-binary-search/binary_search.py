# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.6 Binary Search

# Code 17.6.1
from bisect import bisect_left

prices = [10, 20, 20, 30, 50]
for index, x in enumerate([30, 25]):
    i = bisect_left(prices, x)
    if i < len(prices) and prices[i] == x:
        print(f"    search {index}: {x} found at {i}")
    else:
        print(f"    search {index}: {x} not found, goes at {i}")

# Code 17.6.3
from bisect import bisect_left, bisect_right, insort

prices = [10, 20, 20, 30, 50]
first, end = bisect_left(prices, 20), bisect_right(prices, 20)
print(f"range of 20s: {first}..{end}")
insort(prices, 25)
print(f"after insert: {prices}")

# Code 17.6.5
from itertools import pairwise

timestamps = [3, 7, 7, 12, 20]
print(f"ascending: {all(a <= b for a, b in pairwise(timestamps))}")
print(f"strictly: {all(a < b for a, b in pairwise(timestamps))}")
files = [("a.log", 120), ("b.log", 300), ("c.log", 250)]
print(f"by size: {all(a[1] <= b[1] for a, b in pairwise(files))}")
