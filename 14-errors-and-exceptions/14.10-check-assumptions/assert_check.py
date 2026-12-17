# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.10 Assertions

# Code 14.10.3
def to_fahrenheit(c):
    return c * 9 / 5 + 32

assert to_fahrenheit(100.0) == 212.0
print("conversion checked")

# Code 14.10.1
def average(temps):
    assert len(temps) > 0, "average of no readings"
    return sum(temps) / len(temps)

print(f"average: {average([18.5, 21.0])}")
print(f"average: {average([])}")
