# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.1 Lazy and Eager Evaluation

# Code 15.1.1
def to_fahrenheit(c):
    print(f"converting {c}")
    return c * 9 / 5 + 32

temps = [18.5, 21.0]
lazy = (to_fahrenheit(c) for c in temps)
print("generator built")
for f in lazy:
    print(f"got {f}")

# Code 15.1.3
def to_fahrenheit(c):
    print(f"converting {c}")
    return c * 9 / 5 + 32

temps = [18.5, 21.0]
eager = [to_fahrenheit(c) for c in temps]
print(f"list built: {eager}")
