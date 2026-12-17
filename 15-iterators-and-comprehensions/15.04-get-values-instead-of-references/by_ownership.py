# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.4 Iterating by Value

# Code 15.4.1
temps = [18.5, 21.0, 23.5]
warm = [t for t in temps if t > 20.0]
print(f"warm: {warm}")
print(f"all: {temps}")

# Code 15.4.3
names = ["north", "south", "northeast"]
northern = [n for n in names if n.startswith("n")]
print(f"northern: {northern}")
print(f"all: {names}")

# Code 15.4.5
pending = ["north", "south"]
labels = [name + "-station" for name in pending]
print(f"labels: {labels}")
