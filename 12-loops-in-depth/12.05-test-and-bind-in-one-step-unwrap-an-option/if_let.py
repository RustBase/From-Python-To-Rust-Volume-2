# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.5 Testing and Binding in One Step

# Code 12.5.1
readings = [[18.5, 21.0], []]

for index, temps in enumerate(readings):
    last = temps[-1] if temps else None
    if last is not None:
        print(f"    day {index}: latest: {last}")
    else:
        print(f"    day {index}: no reading yet")

# Code 12.5.3
temps = []

last = temps.pop() if temps else 0.0

print(f"latest: {last}")

# Code 12.5.5
def change(temps):
    if not temps:
        return None
    return temps[-1] - temps[0]

print(f"change: {change([18.5, 21.0])}")
print(f"change: {change([])}")
