# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.1 Creating a List

# Code 11.1.1
readings = []
temps = [18.5, 21.0, 19.2]
hours = list(range(6, 12, 2))
codes = list("NSEW")

print(f"readings: {readings}")
print(f"temps: {temps}")
print(f"hours: {hours}")
print(f"codes: {codes}")

# Code 11.1.3
days = 5
visitors = [0] * days
blink = [1, 0] * 3
seats = [[0] * 3 for _ in range(2)]
shared = [[0] * 3] * 2

seats[0][1] = 1
shared[0][1] = 1

print(f"visitors: {visitors}")
print(f"blink: {blink}")
print(f"seats: {seats}")
print(f"shared: {shared}")

# Code 11.1.5
stamps = []
for minute in range(1440):
    stamps.append(minute * 60)

print(f"count: {len(stamps)}")
print(f"last: {stamps[-1]}")
