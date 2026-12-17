# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.7 Early Exit on a Failed Pattern

# Code 12.7.1
lines = ["retries=3", "verbose", "port=8080"]

for index, line in enumerate(lines):
    if "=" not in line:
        print(f"    line {index}: skipped, no '=': {line}")
        continue
    key, value = line.split("=", 1)
    print(f"    line {index}: {key} -> {value}")

# Code 12.7.3
def latest(temps):
    if not temps:
        return "no readings"
    last = temps[-1]
    return f"latest: {last}"

print(latest([18.5, 21.0]))
print(latest([]))
