# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.3 Slicing a List

# Code 11.3.1
temps = [18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0]

weekdays = temps[0:5]
weekend = temps[5:]
first_three = temps[:3]

print(f"weekdays: {weekdays}")
print(f"weekend: {weekend}")
print(f"first three: {first_three}")

# Code 11.3.3
temps = [18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0]

every_other = temps[::2]

print(f"every other: {every_other}")

# Code 11.3.5
temps = [18.5, 21.0, 19.2, 17.8, 20.1]

temps[1:3] = [20.0, 20.5]
print(f"corrected: {temps}")

temps[1:3] = [20.25]
print(f"averaged: {temps}")
