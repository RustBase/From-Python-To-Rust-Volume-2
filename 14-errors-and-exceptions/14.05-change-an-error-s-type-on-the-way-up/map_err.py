# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.5 Converting an Error During Propagation

# Code 14.5.1
def parse_line(line):
    if "," not in line:
        raise ValueError(f"no comma in '{line}'")
    name, text = line.split(",", 1)
    try:
        t = float(text)
    except ValueError as e:
        raise ValueError(f"bad reading '{text}': {e}") from e
    return name, t

for index, line in enumerate(["north,21.5", "south,n/a", "east"]):
    try:
        name, t = parse_line(line)
        print(f"    line {index}: {name} -> {t}")
    except ValueError as e:
        print(f"    line {index}: error: {e}")

# Code 14.5.3
def sensor_id(text):
    try:
        return int(text)
    except ValueError:
        raise ValueError("sensor id must be a whole number") from None

for index, text in enumerate(["7", "7.5"]):
    try:
        print(f"    text {index}: sensor: {sensor_id(text)}")
    except ValueError as e:
        print(f"    text {index}: error: {e}")
