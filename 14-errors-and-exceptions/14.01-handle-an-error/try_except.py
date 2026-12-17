# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.1 Handling an Error

# Code 14.1.1
for index, text in enumerate(["21.5", "abc", ""]):
    try:
        t = float(text)
    except ValueError as e:
        print(f"    text {index}: '{text}' -> {e}")
    else:
        print(f"    text {index}: '{text}' -> {t} C")

# Code 14.1.3
def reading_or_zero(text):
    try:
        return float(text)
    except ValueError:
        return 0.0

for index, text in enumerate(["21.5", "abc"]):
    print(f"    text {index}: display: {reading_or_zero(text)}")

# Code 14.1.5
total = 0.0
for text in ["21.5", "abc", "18.0"]:
    try:
        total += float(text)
    except ValueError:
        pass
print(f"total: {total}")
