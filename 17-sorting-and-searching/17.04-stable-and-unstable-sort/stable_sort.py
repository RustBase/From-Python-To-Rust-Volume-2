# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.4 Stable and Unstable Sorting

# Code 17.4.1
orders = [("west", 1), ("east", 2), ("west", 3), ("east", 4), ("north", 5)]
by_region = sorted(orders, key=lambda o: o[0])
print(f"by region: {by_region}")

# Code 17.4.3
orders = [("west", 1), ("east", 2), ("west", 3), ("east", 4), ("north", 5)]
newest = sorted(orders, key=lambda o: o[1], reverse=True)
newest.sort(key=lambda o: o[0])
print(f"newest first: {newest}")

# Code 17.4.5
orders = [("west", 1), ("east", 2), ("west", 3), ("east", 4), ("north", 5)]
print(f"by region and id: {sorted(orders, key=lambda o: (o[0], o[1]))}")
print(f"counts: {sorted([5, 2, 9, 2, 7])}")
