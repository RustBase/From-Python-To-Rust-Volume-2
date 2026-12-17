# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.12 Chunks and Sliding Windows

# Code 11.12.1
temps = [18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0]

for i in range(0, len(temps), 3):
    print(f"    batch: {temps[i:i + 3]}")

# Code 11.12.3
temps = [18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0]

full = len(temps) // 3 * 3
for i in range(0, full, 3):
    print(f"    full batch: {temps[i:i + 3]}")
print(f"left over: {temps[full:]}")

# Code 11.12.5
temps = [18.5, 21.0, 19.2, 17.8]

for i in range(len(temps) - 1):
    pair = temps[i:i + 2]
    print(f"    change: {pair[1] - pair[0]:+.1f}")
