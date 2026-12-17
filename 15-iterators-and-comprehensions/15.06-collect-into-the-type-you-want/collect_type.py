# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.6 Collecting into a Chosen Type

# Code 15.6.1
texts = ["18.5", "21.0", "19.5"]
temps = list(float(t) for t in texts)
print(f"temps: {temps}")
print(f"count: {len(temps)}")

# Code 15.6.3
log = ["north", "south", "north"]
stations = set(log)
print(f"stations: {len(stations)}, south: {'south' in stations}")

latest = dict(zip(["north", "south"], [21.5, 18.0]))
print(f"south: {latest.get('south')}")

# Code 15.6.5
code = "N-21a"
digits = "".join(c for c in code if c.isdigit())
print(f"digits: {digits}")
