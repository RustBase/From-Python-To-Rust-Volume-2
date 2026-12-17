# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.14 Joining a List into Text

# Code 11.14.1
codes = ["N", "S", "E", "W"]

line = ", ".join(codes)
packed = "".join(codes)

print(f"line: {line}")
print(f"packed: {packed}")

# Code 11.14.3
temps = [18.5, 21.0, 19.2]

text = ", ".join(str(t) for t in temps)

print(f"text: {text}")
