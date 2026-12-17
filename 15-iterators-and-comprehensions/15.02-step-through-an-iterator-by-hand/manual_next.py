# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.2 Stepping Through an Iterator Manually

# Code 15.2.1
temps = [18.5, 21.0, 19.5]
it = iter(temps)
baseline = next(it)
print(f"baseline: {baseline}")
for t in it:
    print(f"    change: {t - baseline}")
print(f"after the end: {next(it, None)}")

# Code 15.2.3
text = "station,temp\nnorth,21.5\nsouth,18.0"
lines = iter(text.splitlines())
header = next(lines)
print(f"columns: {header}")
for line in lines:
    print(f"    data: {line}")
