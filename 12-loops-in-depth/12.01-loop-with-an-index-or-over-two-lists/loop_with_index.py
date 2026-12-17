# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.1 Looping with an Index or over Two Lists

# Code 12.1.1
codes = ['N', 'S', 'E']

for i, code in enumerate(codes, start=1):
    print(f"    station {i}: {code}")

# Code 12.1.3
codes = ['N', 'S', 'E']
temps = [18.5, 21.0, 19.2]

for code, t in zip(codes, temps):
    print(f"    station {code}: {t}")
