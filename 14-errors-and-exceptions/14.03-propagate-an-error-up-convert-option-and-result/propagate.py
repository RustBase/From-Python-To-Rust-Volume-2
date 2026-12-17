# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.3 Propagating Errors

# Code 14.3.1
def parse_reading(text):
    return float(text)

def daily_range(low, high):
    return parse_reading(high) - parse_reading(low)

for index, (low, high) in enumerate([("12.5", "21.0"), ("12.5", "n/a")]):
    try:
        print(f"    pair {index}: range: {daily_range(low, high)}")
    except ValueError as e:
        print(f"    pair {index}: error: {e}")

# Code 14.3.3
def first_reading(temps):
    if not temps:
        raise ValueError("no readings yet")
    return temps[0]

for index, temps in enumerate([[18.5, 21.0], []]):
    try:
        print(f"    day {index}: first: {first_reading(temps)}")
    except ValueError as e:
        print(f"    day {index}: error: {e}")

# Code 14.3.5
def reading_or_none(text):
    try:
        return float(text)
    except ValueError:
        return None

print(f"display: {reading_or_none('21.5')}")
print(f"display: {reading_or_none('n/a')}")
