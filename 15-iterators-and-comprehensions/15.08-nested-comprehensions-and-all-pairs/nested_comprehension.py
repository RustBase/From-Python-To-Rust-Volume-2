# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.8 Nested Comprehensions and Cartesian Pairs

# Code 15.8.1
days = [[18.5, 21.0], [19.5], [20.0, 22.5]]
week = [t for day in days for t in day]
print(f"week: {week}")

# Code 15.8.3
stations = ["north", "south"]
hours = [6, 12]
plan = [(s, h) for s in stations for h in hours]
print(f"plan: {plan}")

# Code 15.8.5
plan = []
for s in ["north", "south"]:
    for h in [6, 12]:
        plan.append((s, h))
print(f"plan: {plan}")
