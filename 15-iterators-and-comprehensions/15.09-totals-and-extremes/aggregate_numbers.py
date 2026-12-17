# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.9 Totals and Extremes

# Code 15.9.1
visitors = [12, 30, 7]
print(f"total: {sum(visitors)}")
print(f"min: {min(visitors)}, max: {max(visitors)}")

# Code 15.9.3
temps = [18.5, 23.5, 21.0]
print(f"total: {sum(temps)}")
print(f"highest: {max(temps)}")

# Code 15.9.5
readings = [("north", 21.5), ("south", 23.0), ("east", 19.0)]
best = max(readings, key=lambda r: r[1])
print(f"warmest: {best}")
