# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.2 Raising an Error

# Code 14.2.1
def check_reading(t):
    if t < -90.0 or t > 60.0:
        raise ValueError(f"{t} C is outside the sensor range")
    return t

for index, t in enumerate([21.5, 75.0]):
    try:
        print(f"    reading {index}: ok: {check_reading(t)}")
    except ValueError as e:
        print(f"    reading {index}: rejected: {e}")

# Code 14.2.3
def station_name(name):
    if not name:
        raise ValueError("station name is empty")
    elif len(name) > 12:
        raise ValueError(f"station name '{name}' is too long")
    else:
        return name.lower()

for index, name in enumerate(["North", "", "Northern Highlands"]):
    try:
        print(f"    name {index}: stored: {station_name(name)}")
    except ValueError as e:
        print(f"    name {index}: rejected: {e}")
