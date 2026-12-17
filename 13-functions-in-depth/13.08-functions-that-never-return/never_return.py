# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.8 Functions That Never Return

# Code 13.8.1
import sys

def fail(message):
    print(f"error: {message}", file=sys.stderr)
    sys.exit(2)

def station_name(names, i):
    if i >= len(names):
        fail(f"no station {i}")
    return names[i]

names = ["north", "south"]
print(f"station: {station_name(names, 1)}")
print(f"station: {station_name(names, 5)}")
