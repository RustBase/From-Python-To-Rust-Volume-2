# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.6 Counting and Grouping

# Code 18.6.1
from collections import Counter

text = "the cat and the dog and the bird"
counts = Counter(text.split())
print(f"the: {counts['the']}, cat: {counts['cat']}")
ranked = sorted(counts.items(), key=lambda p: (-p[1], p[0]))
print(f"top 2: {ranked[:2]}")

# Code 18.6.3
from collections import defaultdict

pairs = [("dairy", "milk"), ("fruit", "apple"), ("dairy", "eggs"),
         ("fruit", "pear"), ("bakery", "bread")]
groups = defaultdict(list)
for aisle, item in pairs:
    groups[aisle].append(item)
print(f"dairy: {groups['dairy']}")
print(f"aisles: {sorted(groups)}")
