# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.4 Set Operations

# Code 19.4.1
morning = {101, 102, 103, 104}
evening = {103, 104, 105}
print(f"either: {sorted(morning | evening)}")
print(f"both: {sorted(morning & evening)}")
print(f"morning only: {sorted(morning - evening)}")
print(f"one session: {sorted(morning ^ evening)}")

# Code 19.4.3
morning = {101, 102, 103, 104}
evening = {103, 104, 105}
print(f"in both: {len(morning & evening)}")
morning |= evening
print(f"after |=: {sorted(morning)}")
morning &= {101, 105}
print(f"after &=: {sorted(morning)}")

# Code 19.4.5
required = {"read", "write"}
editor = {"read", "write", "publish"}
guest = {"view"}
print(f"editor has all: {required <= editor}")
print(f"strictly more: {required < editor}")
print(f"guest overlaps: {not guest.isdisjoint(required)}")
