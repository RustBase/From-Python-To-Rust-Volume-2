# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.7 Compile Time Functions

# Code 13.7.1
def per_day(minutes):
    return 24 * 60 // minutes

READINGS_PER_DAY = per_day(15)
buffer = [0.0] * READINGS_PER_DAY
print(f"readings per day: {READINGS_PER_DAY}")
print(f"buffer length: {len(buffer)}")

# Code 13.7.3
def round_up_pow2(n):
    size = 1
    while size < n:
        size *= 2
    return size

BUFFER_SIZE = round_up_pow2(96)
print(f"buffer size: {BUFFER_SIZE}")
