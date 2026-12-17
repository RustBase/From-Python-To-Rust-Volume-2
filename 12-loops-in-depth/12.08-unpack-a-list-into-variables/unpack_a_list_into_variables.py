# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.8 Unpacking a List into Variables

# Code 12.8.1
temps = [18.5, 21.0, 19.2, 17.8]

first, second, *rest = temps

print(f"first: {first}, second: {second}")
print(f"rest: {rest}")

# Code 12.8.3
def describe(temps):
    match temps:
        case []:
            return "no readings"
        case [only]:
            return f"one reading: {only}"
        case [first, *_, last]:
            return f"from {first} to {last}"

for index, day in enumerate([[18.5, 21.0, 19.2], [17.8], []]):
    print(f"    day {index}: {describe(day)}")
