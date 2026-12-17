# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.11 Dictionary Comprehensions and Inversion

# Code 18.11.1
names = ["john", "mary", "lee"]
lengths = {n: len(n) for n in names}
long_names = {n: len(n) for n in names if len(n) > 3}
print(f"lengths: {sorted(lengths.items())}")
print(f"long: {sorted(long_names)}")

# Code 18.11.3
prices = {"tea": 300, "cake": 450, "soup": 700}
discounted = {item: p - 50 for item, p in prices.items()}
print(f"discounted: {sorted(discounted.items())}")

# Code 18.11.5
codes = {"US": 1, "CA": 1, "FR": 33}
by_code = {code: country for country, code in codes.items()}
print(f"code 33: {by_code[33]}, entries: {len(by_code)}")
groups = {}
for country, code in codes.items():
    groups.setdefault(code, []).append(country)
print(f"code 1: {sorted(groups[1])}")
