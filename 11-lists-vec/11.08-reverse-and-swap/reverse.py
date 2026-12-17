# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.8 Reversing and Swapping

# Code 11.8.1
temps = [18.5, 21.0, 19.2, 17.8]

newest_first = temps[::-1]
temps.reverse()

print(f"newest first: {newest_first}")
print(f"reversed in place: {temps}")

# Code 11.8.3
temps = [18.5, 21.0, 19.2]

for t in reversed(temps):
    print(f"    reading: {t}")

# Code 11.8.5
temps = [18.5, 21.0, 19.2, 17.8]

temps[1], temps[2] = temps[2], temps[1]

print(f"swapped: {temps}")
