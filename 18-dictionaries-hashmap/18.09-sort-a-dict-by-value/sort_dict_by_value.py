# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.9 Sorting a Dictionary by Value

# Code 18.9.1
counts = {"apple": 3, "pear": 5, "fig": 3, "plum": 1, "kiwi": 5}
ranked = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))
print(f"ranked: {ranked}")

# Code 18.9.3
counts = {"apple": 3, "pear": 5, "fig": 3, "plum": 1, "kiwi": 5}
by_key = sorted(counts.items())
ranked = sorted(by_key, key=lambda kv: kv[1], reverse=True)
print(f"top: {ranked[0]}")
print(f"still: {len(counts)} words")

# Code 18.9.5
averages = {"oslo": 6.5, "cairo": 22.25, "lima": 19.0}
ranked = sorted(averages.items(), key=lambda kv: (-kv[1], kv[0]))
print(f"warmest: {ranked}")
