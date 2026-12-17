# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.8 Finding the Largest and Smallest Items

# Code 17.8.1
import heapq

scores = [72, 95, 60, 88, 95, 41, 77]
print(f"top 3: {heapq.nlargest(3, scores)}")
print(f"bottom 2: {heapq.nsmallest(2, scores)}")
print(f"top 10: {heapq.nlargest(10, scores)}")

# Code 17.8.3
import heapq

players = [("John", 90), ("Mary", 72), ("Lee", 95), ("Kim", 90), ("Sara", 60)]
leaders = heapq.nlargest(3, players, key=lambda p: p[1])
print(f"leaders: {[p[0] for p in leaders]}")

# Code 17.8.5
import heapq

scores = [72, 95, 60, 88, 95, 41, 77]
best = heapq.nlargest(3, scores)
print(f"best 3: {best}")
