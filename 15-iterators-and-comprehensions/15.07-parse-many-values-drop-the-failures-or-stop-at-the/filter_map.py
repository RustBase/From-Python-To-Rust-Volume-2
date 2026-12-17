# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.7 Parsing Many Values with Failures

# Code 15.7.1
def parse_or_none(text):
    try:
        return float(text)
    except ValueError:
        return None

texts = ["18.5", "n/a", "21.0"]
good = [t for t in map(parse_or_none, texts) if t is not None]
print(f"display: {good}")

# Code 15.7.3
for index, day in enumerate([["18.5", "21.0"], ["18.5", "n/a"]]):
    try:
        temps = [float(t) for t in day]
        print(f"    day {index}: archived: {temps}")
    except ValueError as e:
        print(f"    day {index}: rejected: {e}")
