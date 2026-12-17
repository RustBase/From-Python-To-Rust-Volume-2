# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.3 Modifying Elements During Iteration

# Code 15.3.1
temps = [18.5, 21.0, 19.5]
for i in range(len(temps)):
    temps[i] += 0.5
print(f"calibrated: {temps}")

# Code 15.3.3
temps = [18.5, 21.0, 19.5]
corrections = [0.5, -1.0, 0.0]
for i, c in enumerate(corrections):
    temps[i] += c
print(f"corrected: {temps}")
