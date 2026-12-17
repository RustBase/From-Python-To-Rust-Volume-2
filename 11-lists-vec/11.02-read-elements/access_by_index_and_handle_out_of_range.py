# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.2 Reading Elements

# Code 11.2.1
temps = [18.5, 21.0, 19.2, 17.8]

print(f"count: {len(temps)}")
print(f"first: {temps[0]}")
print(f"third: {temps[2]}")
print(f"last: {temps[-1]}")
print(f"second to last: {temps[-2]}")

# Code 11.2.3
temps = [18.5, 21.0, 19.2, 17.8]

for i in [2, 10]:
    try:
        print(f"    reading {i}: {temps[i]}")
    except IndexError:
        print(f"    reading {i}: not taken")

# Code 11.2.5
days = [[18.5, 21.0, 19.2], []]

for temps in days:
    first = temps[0] if temps else None
    last = temps[-1] if temps else None
    print(f"    first: {first}, last: {last}")
