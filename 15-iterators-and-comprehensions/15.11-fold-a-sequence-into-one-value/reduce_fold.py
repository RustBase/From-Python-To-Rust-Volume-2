# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.11 Folding a Sequence into One Value

# Code 15.11.1
from functools import reduce

temps = [18.5, 21.0, 19.5]
count, total = reduce(lambda acc, t: (acc[0] + 1, acc[1] + t), temps, (0, 0.0))
print(f"count: {count}, average: {total / count}")

# Code 15.11.3
from functools import reduce

for index, rain in enumerate([[1.5, 2.5], []]):
    try:
        print(f"    day {index}: rain: {reduce(lambda a, b: a + b, rain)}")
    except TypeError as e:
        print(f"    day {index}: rain: {e}")
