# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.3 Borrowed Lookups for Owned String Keys

# Code 18.3.1
scores = {"john": 3, "mary": 7}
name = "mary"
who, _ = "lee,12".split(",", 1)
print(f"literal: {scores.get('john', 0)}")
print(f"variable: {scores.get(name, 0)}")
print(f"piece: {scores.get(who, 0)}")

# Code 18.3.3
scores = {"john": 3, "mary": 7}
who, points = "lee,12".split(",", 1)
scores[who] = int(points)
scores["john"] = scores.get("john", 0) + 1
print(f"scores: {sorted(scores.items())}")
