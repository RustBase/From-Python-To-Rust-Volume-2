# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.8 Scoped Error Handling

# Code 14.8.1
def report(low, high):
    print(f"report for {low} to {high}")
    try:
        lo = float(low)
        hi = float(high)
        print(f"  range: {hi - lo}")
    except ValueError as e:
        print(f"  range unavailable: {e}")
    print("  report done")

report("12.5", "21.0")
report("12.5", "n/a")

# Code 14.8.3
def check_reading(t):
    if t < -90.0 or t > 60.0:
        raise ValueError(f"{t} C is outside the sensor range")
    return t

for index, text in enumerate(["21.5", "75.0", "n/a"]):
    try:
        print(f"    text {index}: ok: {check_reading(float(text))}")
    except ValueError as e:
        print(f"    text {index}: rejected: {e}")
