# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.2 Iterating over a String

# Code 12.2.1
label = "Ab東"

for ch in label:
    print(f"    char: {ch}")

# Code 12.2.3
label = "Ab東京"

for i, ch in enumerate(label):
    print(f"    index {i}: {ch}")

# Code 12.2.5
label = "Ab東"

for b in label.encode():
    print(f"    byte: {b}")

# Code 12.2.7
label = "Ab東"

mirror = label[::-1]

print(f"mirror: {mirror}")
