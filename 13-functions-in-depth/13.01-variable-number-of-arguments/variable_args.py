# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.1 Variable Numbers of Arguments

# Code 13.1.1
def total(*counts):
    result = 0
    for c in counts:
        result += c
    return result

print(f"two days: {total(12, 30)}")
print(f"three days: {total(12, 30, 7)}")
week = [5, 8, 13]
print(f"from a list: {total(*week)}")

# Code 13.1.3
def log(level, *messages):
    for m in messages:
        print(f"[{level}] {m}")

log("INFO", "sensor online", "uplink ok")
log("WARN", "battery low")
