# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.3 Named Extra Arguments

# Code 13.3.1
def tag(reading, **labels):
    parts = [f"{k}={v}" for k, v in labels.items()]
    return f"{reading} [{', '.join(parts)}]"

print("labeled:", tag(21.0, station="north", unit="C"))
print("unlabeled:", tag(18.5))

# Code 13.3.3
def unit_of(**labels):
    return labels.get("unit", "C")

print(f"unit: {unit_of(station='north', unit='F')}")
print(f"unit: {unit_of(station='north')}")
