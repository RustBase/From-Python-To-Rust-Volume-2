# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.2 Skipping and Taking Items

# Code 16.2.1
from itertools import islice

rows = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"]
size = 3
for number in [2, 3, 4]:
    start = (number - 1) * size
    page = list(islice(rows, start, start + size))
    print(f"    page {number}: {page}")

# Code 16.2.3
from itertools import islice

rows = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"]
every_other = list(islice(rows, 1, 7, 2))
print(f"every other: {every_other}")

# Code 16.2.5
from itertools import islice

rows = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"]
stream = iter(rows)
header = list(islice(stream, 2))
body = list(islice(stream, 3))
rest = list(stream)
print(f"header: {header}")
print(f"body: {body}")
print(f"rest: {rest}")
