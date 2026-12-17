# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.5 Transforming and Filtering a List

# Code 15.5.1
temps = [18.5, -3.0, 21.0]
shown = [t * 9 / 5 + 32 for t in temps if t >= 0.0]
print(f"fahrenheit: {shown}")

# Code 15.5.3
def to_fahrenheit(c):
    return c * 9 / 5 + 32

def is_valid(c):
    return c >= 0.0

temps = [18.5, -3.0, 21.0]
shown = list(map(to_fahrenheit, filter(is_valid, temps)))
print(f"fahrenheit: {shown}")

# Code 15.5.5
names = ["north", "", "south"]
labels = [n.upper() for n in names if n]
print(f"labels: {labels}")
