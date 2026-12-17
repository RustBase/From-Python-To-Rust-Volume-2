# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.5 Sorted Sets

# Code 19.5.1
booked = set([14, 9, 11, 9, 16])
print(f"hours: {sorted(booked)}")
print(f"first: {min(booked)}, last: {max(booked)}")
print(f"10 to 15: {[h for h in sorted(booked) if 10 <= h < 15]}")
print(f"from noon: {min(h for h in booked if h >= 12)}")

# Code 19.5.3
booked = {9, 11, 14, 16}
earliest = min(booked)
booked.remove(earliest)
print(f"canceled: {earliest}, left: {sorted(booked)}")
