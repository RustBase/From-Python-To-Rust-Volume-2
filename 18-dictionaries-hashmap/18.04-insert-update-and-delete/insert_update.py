# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.4 Modifying Entries

# Code 18.4.1
scores = {"john": 10, "mary": 7}
scores["lee"] = 4
old = scores.get("mary")
scores["mary"] = 9
print(f"mary was {old}")
scores["john"] += 5
print(f"scores: {sorted(scores.items())}")

# Code 18.4.3
scores = {"john": 15, "mary": 9}
scores.update({"kim": 1, "mary": 6})
print(f"scores: {sorted(scores.items())}")

# Code 18.4.5
scores = {"john": 15, "mary": 6, "lee": 4, "kim": 0}
removed = scores.pop("lee")
print(f"removed lee: {removed}")
ghost = scores.pop("ghost", 0)
print(f"ghost: {ghost}")
scores = {name: s for name, s in scores.items() if s > 0}
print(f"scores: {sorted(scores.items())}")
