# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.10 Merging Two Dictionaries

# Code 18.10.1
counted = {"apples": 3, "pears": 5}
recount = {"pears": 2, "plums": 7}
latest = {**counted, **recount}
print(f"latest: {sorted(latest.items())}")
print(f"counted kept: {sorted(counted.items())}")

# Code 18.10.3
counted = {"apples": 3, "pears": 5}
recount = {"pears": 2, "plums": 7}
counted |= recount
print(f"counted: {sorted(counted.items())}")

# Code 18.10.5
counted = {"apples": 3, "pears": 5}
recount = {"pears": 2, "plums": 7}
added = counted.copy()
for name, n in recount.items():
    added[name] = added.get(name, 0) + n
print(f"added: {sorted(added.items())}")
