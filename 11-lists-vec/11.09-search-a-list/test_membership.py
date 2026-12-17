# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.9 Searching a List

# Code 11.9.1
codes = ['N', 'S', 'E', 'N', 'W']

print(f"has E: {'E' in codes}")
print(f"has X: {'X' in codes}")
print(f"index of W: {codes.index('W')}")
print(f"count of N: {codes.count('N')}")

# Code 11.9.3
temps = [18.5, 21.0, 19.2, 22.4, 17.8]

first_warm = next((i for i, t in enumerate(temps) if t > 20.0), None)
last_warm = next((i for i in range(len(temps) - 1, -1, -1)
                  if temps[i] > 20.0), None)

print(f"first warm: {first_warm}")
print(f"last warm: {last_warm}")
