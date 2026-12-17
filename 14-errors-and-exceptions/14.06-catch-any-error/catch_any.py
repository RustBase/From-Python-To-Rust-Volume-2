# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.6 Catching Any Error

# Code 14.6.1
def load(line):
    name, count, temp = line.split(",")
    return name, int(count), float(temp)

lines = ["north,3,21.5", "south,x,18.0", "east,2,n/a", "west"]
for index, line in enumerate(lines):
    try:
        name, count, temp = load(line)
        print(f"    row {index}: {name}: {count} sensors, {temp} C")
    except Exception as e:
        print(f"    row {index}: skipped '{line}': {e}")
