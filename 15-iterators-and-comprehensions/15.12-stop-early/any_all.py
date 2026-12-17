# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.12 Stopping Iteration Early

# Code 15.12.1
temps = [18.5, 21.0, 19.5, 22.0]
print(f"any above 30: {any(t > 30.0 for t in temps)}")
print(f"all above 0: {all(t > 0.0 for t in temps)}")

# Code 15.12.3
temps = [18.5, 21.0, 19.5, 22.0]
first = next((t for t in temps if t > 20.0), None)
where = next((i for i, t in enumerate(temps) if t > 20.0), None)
print(f"first above 20: {first} at {where}")

# Code 15.12.5
from itertools import takewhile

log = [18.5, 21.0, -999.0, 19.5]
valid = list(takewhile(lambda t: t != -999.0, log))
print(f"before the outage: {valid}")
