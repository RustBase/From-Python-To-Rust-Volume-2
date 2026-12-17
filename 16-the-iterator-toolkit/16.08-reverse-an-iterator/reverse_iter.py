# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.8 Reversing an Iterator

# Code 16.8.1
readings = [12, 7, 30, 18, 5]
big = (r for r in readings if r >= 10)
newest_first = list(reversed(list(big)))
print(f"newest first: {newest_first}")

# Code 16.8.3
def doublings():
    x = 1
    while x <= 16:
        yield x
        x *= 2

largest_first = list(reversed(list(doublings())))
print(f"largest first: {largest_first}")

# Code 16.8.5
for index, word in enumerate(["stressed", "日本"]):
    print(f"    word {index}: {word} -> {word[::-1]}")
